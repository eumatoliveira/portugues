//! Name resolution and beginner-friendly checks over the canonical AST.
//! Verificação de nomes e de tipos. O tipo é descoberto pelo valor, sem anotações.
//!
//! Only certain mistakes are reported here. When a type is unknown (parameters,
//! list items, variables that change), the runtime checks the value instead.

use std::collections::{BTreeMap, BTreeSet};

use crate::ast::{
    Expr, ExprKind, Funcao, Instrucao, InstrucaoKind, Item, Nome, OpBinario, OpUnario, ParteTexto,
    Programa,
};
use crate::diagnostico::{texto_local, Diagnostico, Faixa};
use crate::idioma::{dobrar_acentos, FuncaoNativa, Idioma};

/// Types that the checker can know before running.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    /// Any number.
    Numero,
    /// Text.
    Texto,
    /// `verdadeiro` or `falso`.
    Logico,
    /// List with any items.
    Lista,
    /// Known only when the program runs.
    Desconhecido,
}

impl Tipo {
    /// Name shown in messages.
    pub fn nome(self, idioma: Idioma) -> &'static str {
        match self {
            Tipo::Numero => texto_local(idioma, "número", "number", "número"),
            Tipo::Texto => texto_local(idioma, "texto", "text", "texto"),
            Tipo::Logico => {
                texto_local(idioma, "verdadeiro/falso", "true/false", "verdadero/falso")
            }
            Tipo::Lista => texto_local(idioma, "lista", "list", "lista"),
            Tipo::Desconhecido => {
                texto_local(idioma, "qualquer valor", "any value", "cualquier valor")
            }
        }
    }
}

/// Facts used by the generator. Names are keyed by the byte where they appear.
#[derive(Debug, Clone, Default)]
pub struct ResultadoSemantica {
    /// Diagnostics.
    pub diagnosticos: Vec<Diagnostico>,
    /// JavaScript name for each occurrence of a user name.
    pub nomes: BTreeMap<usize, String>,
    /// Calls to built-in functions.
    pub nativas: BTreeMap<usize, FuncaoNativa>,
    /// Known type of each expression.
    pub tipos: BTreeMap<u32, Tipo>,
    /// JavaScript names of functions that wait for an answer (`leia`).
    pub assincronas: BTreeSet<String>,
    /// Where `nome = valor` creates the name on the same line.
    pub criacoes: BTreeSet<usize>,
    /// Names created inside a block, by function. The empty key is the top of the file.
    pub antecipados: BTreeMap<String, Vec<String>>,
    /// Uses of a name that may not have a value yet. They are checked when running.
    pub incertos: BTreeSet<usize>,
}

#[derive(Debug, Clone)]
struct Variavel {
    js: String,
    mutavel: bool,
    tipo: Tipo,
    global: bool,
}

#[derive(Debug, Clone)]
struct InfoFuncao {
    js: String,
    params: usize,
    devolve: bool,
}

#[derive(Debug, Default)]
struct Dependencias {
    globais: BTreeSet<String>,
    chamadas: BTreeSet<String>,
    le: bool,
}

/// Name created by `nome = valor`, kept to find spelling mistakes.
#[derive(Debug)]
struct Criado {
    js: String,
    nome: Nome,
    parecido: Option<String>,
}

/// Checks the program and resolves every name.
pub fn verificar(programa: &Programa) -> ResultadoSemantica {
    let mut v = Verificador {
        idioma: programa.idioma,
        escopos: vec![BTreeMap::new()],
        funcoes: BTreeMap::new(),
        usados: BTreeMap::new(),
        trocados: BTreeSet::new(),
        antecipados: BTreeSet::new(),
        com_valor: BTreeSet::new(),
        criados: Vec::new(),
        lidos: BTreeSet::new(),
        funcao_atual: None,
        dependencias: BTreeMap::new(),
        globais_prontas: BTreeSet::new(),
        chamadas_no_topo: Vec::new(),
        saida: ResultadoSemantica::default(),
    };
    v.programa(programa);
    v.saida
}

struct Verificador {
    idioma: Idioma,
    escopos: Vec<BTreeMap<String, Variavel>>,
    funcoes: BTreeMap<String, InfoFuncao>,
    /// How many times each JavaScript base name was already given.
    usados: BTreeMap<String, usize>,
    /// Names that receive a new value somewhere. Their type can change.
    trocados: BTreeSet<String>,
    /// JavaScript names created inside a block and visible after it.
    antecipados: BTreeSet<String>,
    /// From `antecipados`, the ones that surely have a value at this point.
    com_valor: BTreeSet<String>,
    criados: Vec<Criado>,
    /// JavaScript names whose value is used somewhere.
    lidos: BTreeSet<String>,
    funcao_atual: Option<String>,
    dependencias: BTreeMap<String, Dependencias>,
    globais_prontas: BTreeSet<String>,
    /// Calls outside functions, with the globals that already had a value.
    chamadas_no_topo: Vec<(String, Faixa, BTreeSet<String>)>,
    saida: ResultadoSemantica,
}

impl Verificador {
    fn t(&self, pt: &'static str, en: &'static str, es: &'static str) -> &'static str {
        texto_local(self.idioma, pt, en, es)
    }

    fn msg(&self, pt: String, en: String, es: String) -> String {
        match self.idioma {
            Idioma::Pt => pt,
            Idioma::En => en,
            Idioma::Es => es,
        }
    }

    fn erro(
        &mut self,
        codigo: &'static str,
        faixa: Faixa,
        titulo: impl Into<String>,
        mensagem: impl Into<String>,
    ) {
        self.saida
            .diagnosticos
            .push(Diagnostico::erro(codigo, faixa, titulo, mensagem));
    }

    /// Gives a JavaScript name that no other declaration in the file has.
    fn nome_js(&mut self, nome: &str) -> String {
        let n = self.usados.entry(nome.to_owned()).or_insert(0);
        *n += 1;
        if *n > 1 {
            format!("{nome}${n}")
        } else if eh_reservada_js(nome) {
            format!("{nome}$")
        } else {
            nome.to_owned()
        }
    }

    fn programa(&mut self, programa: &Programa) {
        let mut vezes = BTreeMap::new();
        for item in &programa.itens {
            match item {
                Item::Funcao(f) => {
                    for p in &f.params {
                        contar(&mut vezes, p, false);
                    }
                    contar_trocas(&f.corpo, &mut vezes);
                    self.registrar_funcao(f);
                }
                Item::Instrucao(i) => contar_trocas(std::slice::from_ref(i), &mut vezes),
            }
        }
        // One single `nome = valor` only creates the name. More than that can change its type.
        self.trocados = vezes
            .into_iter()
            .filter(|(_, (total, trocas))| *trocas > 0 && *total > 1)
            .map(|(n, _)| n)
            .collect();
        // First the top-level code, so functions can use globals from any line.
        for item in &programa.itens {
            if let Item::Instrucao(i) = item {
                self.instrucao(i);
            }
        }
        for item in &programa.itens {
            if let Item::Funcao(f) = item {
                self.funcao(f);
            }
        }
        self.propagar_dependencias();
        self.conferir_ordem();
        self.conferir_escrita();
        self.saida.diagnosticos.sort_by_key(|d| d.faixa.inicio.byte);
    }

    fn registrar_funcao(&mut self, f: &Funcao) {
        let nome = &f.nome.texto;
        if f.eh_principal && !f.params.is_empty() {
            let titulo = self.t(
                "A função principal não recebe valores",
                "The main function takes no values",
                "La función principal no recibe valores",
            );
            let msg = self.t(
                "Ela começa sozinha. Deixe os parênteses vazios.",
                "It starts by itself. Leave the parentheses empty.",
                "Empieza sola. Deja los paréntesis vacíos.",
            );
            self.erro("PTG-0304", f.nome.span, titulo, msg);
        }
        let ocupado =
            FuncaoNativa::buscar(self.idioma, nome).is_some_and(|nativa| !nativa.cede_o_nome());
        if ocupado || self.funcoes.contains_key(nome) {
            self.erro_repetido(&f.nome);
        }
        let js = self.nome_js(nome);
        self.saida.nomes.insert(f.nome.span.inicio.byte, js.clone());
        self.dependencias
            .insert(js.clone(), Dependencias::default());
        self.funcoes.insert(
            nome.clone(),
            InfoFuncao {
                js,
                params: f.params.len(),
                devolve: devolve_valor(&f.corpo),
            },
        );
    }

    fn funcao(&mut self, f: &Funcao) {
        let js = self.saida.nomes[&f.nome.span.inicio.byte].clone();
        self.funcao_atual = Some(js);
        self.com_valor.clear();
        self.escopos.push(BTreeMap::new());
        for p in &f.params {
            self.declarar(p, true, Tipo::Desconhecido);
        }
        for i in &f.corpo {
            self.instrucao(i);
        }
        self.escopos.pop();
        self.funcao_atual = None;
        if devolve_valor(&f.corpo) && !sempre_devolve(&f.corpo) {
            let titulo = self.t(
                "Falta um `retorne` em algum caminho",
                "A `return` is missing in some path",
                "Falta un `retorna` en algún camino",
            );
            let msg = self.msg(
                format!(
                    "`{}` devolve um valor só às vezes. Coloque um `retorne` no fim.",
                    f.nome.texto
                ),
                format!(
                    "`{}` returns a value only sometimes. Add a `return` at the end.",
                    f.nome.texto
                ),
                format!(
                    "`{}` devuelve un valor solo a veces. Pon un `retorna` al final.",
                    f.nome.texto
                ),
            );
            self.erro("PTG-0205", f.nome.span, titulo, msg);
        }
    }

    fn erro_repetido(&mut self, nome: &Nome) {
        let titulo = self.t(
            "Este nome já existe",
            "This name already exists",
            "Este nombre ya existe",
        );
        let msg = self.msg(
            format!("`{}` já está em uso. Escolha outro nome.", nome.texto),
            format!("`{}` is already in use. Choose another name.", nome.texto),
            format!("`{}` ya está en uso. Elige otro nombre.", nome.texto),
        );
        self.erro("PTG-0303", nome.span, titulo, msg);
    }

    fn declarar(&mut self, nome: &Nome, mutavel: bool, tipo: Tipo) {
        let global = self.escopos.len() == 1;
        let topo = self.escopos.len() - 1;
        if self.escopos[topo].contains_key(&nome.texto)
            || (global && self.funcoes.contains_key(&nome.texto))
        {
            self.erro_repetido(nome);
        }
        let js = self.nome_js(&nome.texto);
        self.saida.nomes.insert(nome.span.inicio.byte, js.clone());
        if global {
            self.globais_prontas.insert(js.clone());
        }
        let tipo = if self.trocados.contains(&nome.texto) {
            Tipo::Desconhecido
        } else {
            tipo
        };
        self.escopos[topo].insert(
            nome.texto.clone(),
            Variavel {
                js,
                mutavel,
                tipo,
                global,
            },
        );
    }

    fn buscar(&self, nome: &str) -> Option<Variavel> {
        self.escopos.iter().rev().find_map(|e| e.get(nome)).cloned()
    }

    /// Resolves a variable and records which globals each function needs.
    fn usar(&mut self, nome: &str, faixa: Faixa) -> Option<Variavel> {
        let v = self.buscar(nome)?;
        if self.antecipados.contains(&v.js) && !self.com_valor.contains(&v.js) {
            self.saida.incertos.insert(faixa.inicio.byte);
        }
        self.saida.nomes.insert(faixa.inicio.byte, v.js.clone());
        if v.global {
            if let Some(d) = self
                .funcao_atual
                .as_ref()
                .and_then(|f| self.dependencias.get_mut(f))
            {
                d.globais.insert(v.js.clone());
            }
        }
        Some(v)
    }

    fn bloco(&mut self, itens: &[Instrucao]) {
        self.escopos.push(BTreeMap::new());
        for i in itens {
            self.instrucao(i);
        }
        self.escopos.pop();
    }

    /// A loop can run zero times, so it never gives a sure value to a name.
    fn corpo_de_laco(&mut self, corpo: &[Instrucao]) {
        let antes = self.com_valor.clone();
        self.bloco(corpo);
        self.com_valor = antes;
    }

    fn instrucao(&mut self, inst: &Instrucao) {
        match &inst.kind {
            InstrucaoKind::DeclVar {
                mutavel,
                nome,
                valor,
            } => {
                let tipo = self.expr(valor);
                self.declarar(nome, *mutavel, tipo);
            }
            InstrucaoKind::Atribuicao {
                nome,
                indice,
                valor,
            } => self.atribuicao(nome, indice.as_ref(), valor),
            InstrucaoKind::Retorne(valor) => {
                if let Some(v) = valor {
                    self.expr(v);
                }
            }
            InstrucaoKind::Pare | InstrucaoKind::Continue => {}
            InstrucaoKind::Se {
                condicao,
                entao,
                senao,
            } => {
                self.condicao(condicao);
                let antes = self.com_valor.clone();
                self.bloco(entao);
                let depois_entao = std::mem::replace(&mut self.com_valor, antes);
                let senao = senao.as_deref().unwrap_or_default();
                self.bloco(senao);
                // A name surely has a value when both paths that go on give it one.
                if sai_do_bloco(senao) {
                    self.com_valor = depois_entao;
                } else if !sai_do_bloco(entao) {
                    self.com_valor.retain(|n| depois_entao.contains(n));
                }
            }
            InstrucaoKind::Enquanto { condicao, corpo } => {
                self.condicao(condicao);
                self.corpo_de_laco(corpo);
            }
            InstrucaoKind::Repita { vezes, corpo } => {
                let t = self.expr(vezes);
                if !matches!(t, Tipo::Numero | Tipo::Desconhecido) {
                    self.erro_para(vezes.span, t);
                }
                self.corpo_de_laco(corpo);
            }
            InstrucaoKind::Para {
                nome,
                inicio,
                fim,
                corpo,
            } => {
                let ti = self.expr(inicio);
                let tipo = if let Some(f) = fim {
                    let tf = self.expr(f);
                    for (t, e) in [(ti, inicio), (tf, f)] {
                        if !matches!(t, Tipo::Numero | Tipo::Desconhecido) {
                            self.erro_para(e.span, t);
                        }
                    }
                    Tipo::Numero
                } else {
                    match ti {
                        Tipo::Texto => Tipo::Texto,
                        Tipo::Lista | Tipo::Desconhecido => Tipo::Desconhecido,
                        _ => {
                            self.erro_para(inicio.span, ti);
                            Tipo::Desconhecido
                        }
                    }
                };
                self.escopos.push(BTreeMap::new());
                self.declarar(nome, true, tipo);
                self.corpo_de_laco(corpo);
                self.escopos.pop();
            }
            InstrucaoKind::Expressao(e) => {
                if let ExprKind::Chamada { nome, args } = &e.kind {
                    self.chamada(e, nome, args);
                } else {
                    self.expr(e);
                }
            }
        }
    }

    fn erro_para(&mut self, faixa: Faixa, tipo: Tipo) {
        let titulo = self.t(
            "Não dá para repetir com este valor",
            "Cannot loop over this value",
            "No se puede repetir con este valor",
        );
        let nome = tipo.nome(self.idioma);
        let msg = self.msg(
            format!("Encontramos {nome}. Use uma lista ou uma contagem: `1 até 5`."),
            format!("We found {nome}. Use a list or a count: `1 to 5`."),
            format!("Encontramos {nome}. Usa una lista o una cuenta: `1 hasta 5`."),
        );
        self.erro("PTG-0206", faixa, titulo, msg);
    }

    fn atribuicao(&mut self, nome: &Nome, indice: Option<&Expr>, valor: &Expr) {
        let tipo = self.expr(valor);
        if let Some(i) = indice {
            self.indice(i);
        }
        let Some(v) = self.usar(&nome.texto, nome.span) else {
            if indice.is_none() {
                self.criar(nome, tipo);
            } else {
                self.erro_nome(nome, false);
            }
            return;
        };
        if indice.is_none() {
            self.saida.incertos.remove(&nome.span.inicio.byte);
            self.com_valor.insert(v.js.clone());
        }
        if indice.is_none() && !v.mutavel {
            let titulo = self.t(
                "Uma constante não muda",
                "A constant does not change",
                "Una constante no cambia",
            );
            let msg = self.msg(
                format!(
                    "`{}` foi criada com `constante`. Apague a palavra `constante` para poder mudar.",
                    nome.texto
                ),
                format!(
                    "`{}` was created with `constant`. Remove the word `constant` to change it.",
                    nome.texto
                ),
                format!(
                    "`{}` se creó con `constante`. Borra la palabra `constante` para poder cambiarla.",
                    nome.texto
                ),
            );
            self.erro("PTG-0302", nome.span, titulo, msg);
        }
        if indice.is_some() && !matches!(v.tipo, Tipo::Lista | Tipo::Desconhecido) {
            self.erro_lista(nome.span, v.tipo);
        }
    }

    /// `nome = valor` with a new name. The name belongs to the whole function or file.
    fn criar(&mut self, nome: &Nome, tipo: Tipo) {
        let parecido = self.parecido(&nome.texto, false);
        let base = usize::from(self.funcao_atual.is_some());
        let blocos = self.escopos.split_off(base + 1);
        self.declarar(nome, true, tipo);
        let js = self.saida.nomes[&nome.span.inicio.byte].clone();
        if blocos.is_empty() {
            self.saida.criacoes.insert(nome.span.inicio.byte);
        } else {
            let dono = self.funcao_atual.clone().unwrap_or_default();
            self.saida
                .antecipados
                .entry(dono)
                .or_default()
                .push(js.clone());
            self.antecipados.insert(js.clone());
            self.com_valor.insert(js.clone());
        }
        self.escopos.extend(blocos);
        self.criados.push(Criado {
            js,
            nome: nome.clone(),
            parecido,
        });
    }

    /// A new name that is never used and looks like another one is probably a mistake.
    fn conferir_escrita(&mut self) {
        for c in std::mem::take(&mut self.criados) {
            let Some(parecido) = c.parecido.filter(|p| {
                !self.lidos.contains(&c.js)
                    && p.chars().count().min(c.nome.texto.chars().count()) > 2
            }) else {
                continue;
            };
            let n = &c.nome.texto;
            let titulo = self.t(
                "Este nome novo não é usado",
                "This new name is not used",
                "Este nombre nuevo no se usa",
            );
            let msg = self.msg(
                format!("`{n}` guarda um valor, mas ninguém usa. Já existe `{parecido}`."),
                format!("`{n}` stores a value, but nothing uses it. `{parecido}` already exists."),
                format!("`{n}` guarda un valor, pero nadie lo usa. Ya existe `{parecido}`."),
            );
            let sugestao = self.msg(
                format!("Você quis dizer `{parecido}`?"),
                format!("Did you mean `{parecido}`?"),
                format!("¿Quisiste decir `{parecido}`?"),
            );
            self.saida.diagnosticos.push(
                Diagnostico::aviso("PTG-0305", c.nome.span, titulo, msg).com_sugestao(sugestao),
            );
        }
    }

    fn erro_lista(&mut self, faixa: Faixa, tipo: Tipo) {
        let titulo = self.t(
            "Só listas têm posições",
            "Only lists have positions",
            "Solo las listas tienen posiciones",
        );
        let nome = tipo.nome(self.idioma);
        let msg = self.msg(
            format!("Aqui há {nome}. Use `[posição]` depois de uma lista."),
            format!("Here we have {nome}. Use `[position]` after a list."),
            format!("Aquí hay {nome}. Usa `[posición]` después de una lista."),
        );
        self.erro("PTG-0207", faixa, titulo, msg);
    }

    fn indice(&mut self, i: &Expr) {
        let t = self.expr(i);
        if !matches!(t, Tipo::Numero | Tipo::Desconhecido) {
            let titulo = self.t(
                "A posição precisa ser um número",
                "The position must be a number",
                "La posición debe ser un número",
            );
            let msg = self.t(
                "A primeira posição é 0, a segunda é 1.",
                "The first position is 0, the second is 1.",
                "La primera posición es 0, la segunda es 1.",
            );
            self.erro("PTG-0207", i.span, titulo, msg);
        }
    }

    fn condicao(&mut self, e: &Expr) {
        let t = self.expr(e);
        if matches!(t, Tipo::Logico | Tipo::Desconhecido) {
            return;
        }
        let titulo = self.t(
            "Falta uma pergunta de sim ou não",
            "A yes or no question is missing",
            "Falta una pregunta de sí o no",
        );
        let nome = t.nome(self.idioma);
        let msg = self.msg(
            format!("Encontramos {nome}. Compare com algo, por exemplo: `idade >= 18`."),
            format!("We found {nome}. Compare it, for example: `age >= 18`."),
            format!("Encontramos {nome}. Compáralo, por ejemplo: `edad >= 18`."),
        );
        self.erro("PTG-0202", e.span, titulo, msg);
    }

    /// Checks an expression that must have a value.
    fn expr(&mut self, e: &Expr) -> Tipo {
        let tipo = match &e.kind {
            ExprKind::Inteiro(_) | ExprKind::Real(_) => Tipo::Numero,
            ExprKind::Texto(_) => Tipo::Texto,
            ExprKind::Logico(_) => Tipo::Logico,
            ExprKind::TextoInterpolado(partes) => {
                for p in partes {
                    if let ParteTexto::Expr(e) = p {
                        self.expr(e);
                    }
                }
                Tipo::Texto
            }
            ExprKind::Lista(itens) => {
                for i in itens {
                    self.expr(i);
                }
                Tipo::Lista
            }
            ExprKind::Ident(nome) => match self.usar(nome, e.span) {
                Some(v) => {
                    self.lidos.insert(v.js);
                    v.tipo
                }
                None => {
                    let nome = Nome {
                        texto: nome.clone(),
                        span: e.span,
                    };
                    self.erro_nome(&nome, false);
                    Tipo::Desconhecido
                }
            },
            ExprKind::Indice { alvo, indice } => {
                let t = self.expr(alvo);
                self.indice(indice);
                if !matches!(t, Tipo::Lista | Tipo::Desconhecido) {
                    self.erro_lista(alvo.span, t);
                }
                Tipo::Desconhecido
            }
            ExprKind::Unario { op, expr } => {
                let t = self.expr(expr);
                let (certo, simbolo) = match op {
                    OpUnario::Neg => (Tipo::Numero, "-"),
                    OpUnario::Nao => (Tipo::Logico, self.t("não", "not", "no")),
                };
                if t != certo && t != Tipo::Desconhecido {
                    self.erro_operador(e.span, simbolo, t, None);
                }
                certo
            }
            ExprKind::Binario { op, esq, dir } => {
                let a = self.expr(esq);
                let b = self.expr(dir);
                self.binario(e.span, *op, a, b)
            }
            ExprKind::Chamada { nome, args } => match self.chamada(e, nome, args) {
                Some(t) => t,
                None => {
                    let titulo = self.t(
                        "Esta função não devolve valor",
                        "This function returns no value",
                        "Esta función no devuelve un valor",
                    );
                    let msg = self.msg(
                        format!("Use `{}` sozinha em uma linha. Para devolver um valor, ela precisa de `retorne`.", nome.texto),
                        format!("Use `{}` alone on a line. To give a value back, it needs `return`.", nome.texto),
                        format!("Usa `{}` sola en una línea. Para devolver un valor necesita `retorna`.", nome.texto),
                    );
                    self.erro("PTG-0212", e.span, titulo, msg);
                    Tipo::Desconhecido
                }
            },
        };
        self.saida.tipos.insert(e.id, tipo);
        tipo
    }

    fn binario(&mut self, faixa: Faixa, op: OpBinario, a: Tipo, b: Tipo) -> Tipo {
        use OpBinario::*;
        let livre = |t: Tipo| t == Tipo::Desconhecido;
        let ambos = |t: Tipo| (a == t || livre(a)) && (b == t || livre(b));
        let (certo, tipo) = match op {
            Soma if a == Tipo::Texto || b == Tipo::Texto => (ambos(Tipo::Texto), Tipo::Texto),
            Soma if a == Tipo::Numero || b == Tipo::Numero => (ambos(Tipo::Numero), Tipo::Numero),
            Soma => (livre(a) && livre(b), Tipo::Desconhecido),
            Sub | Mult | Div | Mod => (ambos(Tipo::Numero), Tipo::Numero),
            Igual | Diferente => (a == b || livre(a) || livre(b), Tipo::Logico),
            Menor | MenorIgual | Maior | MaiorIgual => {
                (ambos(Tipo::Numero) || ambos(Tipo::Texto), Tipo::Logico)
            }
            E | Ou => (ambos(Tipo::Logico), Tipo::Logico),
        };
        if !certo {
            let simbolo = match op {
                E => self.t("e", "and", "y"),
                Ou => self.t("ou", "or", "o"),
                _ => op.simbolo(),
            };
            self.erro_operador(faixa, simbolo, a, Some(b));
        }
        tipo
    }

    fn erro_operador(&mut self, faixa: Faixa, op: &str, a: Tipo, b: Option<Tipo>) {
        let titulo = self.t(
            "Estes valores não combinam",
            "These values do not match",
            "Estos valores no combinan",
        );
        let na = a.nome(self.idioma);
        let msg = match b {
            Some(b) => {
                let nb = b.nome(self.idioma);
                self.msg(
                    format!("Não dá para usar `{op}` entre {na} e {nb}."),
                    format!("You cannot use `{op}` between {na} and {nb}."),
                    format!("No se puede usar `{op}` entre {na} y {nb}."),
                )
            }
            None => self.msg(
                format!("Não dá para usar `{op}` com {na}."),
                format!("You cannot use `{op}` with {na}."),
                format!("No se puede usar `{op}` con {na}."),
            ),
        };
        let mut d = Diagnostico::erro("PTG-0203", faixa, titulo, msg);
        if matches!(
            (a, b),
            (Tipo::Texto, Some(Tipo::Numero)) | (Tipo::Numero, Some(Tipo::Texto))
        ) {
            d = d.com_sugestao(self.t(
                "Para juntar em uma frase: `\"Total: {valor}\"`. Para fazer conta: `número(valor)`.",
                "To join in a sentence: `\"Total: {value}\"`. To calculate: `number(value)`.",
                "Para unir en una frase: `\"Total: {valor}\"`. Para calcular: `número(valor)`.",
            ));
        }
        self.saida.diagnosticos.push(d);
    }

    /// Checks a call. `None` means that the function gives no value back.
    fn chamada(&mut self, e: &Expr, nome: &Nome, args: &[Expr]) -> Option<Tipo> {
        if let Some(info) = self.funcoes.get(&nome.texto).cloned() {
            for a in args {
                self.expr(a);
            }
            self.saida
                .nomes
                .insert(nome.span.inicio.byte, info.js.clone());
            self.registrar_chamada(&info.js, nome.span);
            if args.len() != info.params {
                self.erro_quantidade(e.span, &nome.texto, &info.params.to_string(), args.len());
            }
            return info.devolve.then_some(Tipo::Desconhecido);
        }
        if let Some(nativa) = FuncaoNativa::buscar(self.idioma, &nome.texto) {
            return self.nativa(e, nome, nativa, args);
        }
        for a in args {
            self.expr(a);
        }
        if self.buscar(&nome.texto).is_some() {
            let titulo = self.t(
                "Isto não é uma função",
                "This is not a function",
                "Esto no es una función",
            );
            let msg = self.msg(
                format!("`{}` guarda um valor. Use sem parênteses.", nome.texto),
                format!(
                    "`{}` holds a value. Use it without parentheses.",
                    nome.texto
                ),
                format!("`{}` guarda un valor. Úsalo sin paréntesis.", nome.texto),
            );
            self.erro("PTG-0211", nome.span, titulo, msg);
        } else {
            self.erro_nome(nome, true);
        }
        Some(Tipo::Desconhecido)
    }

    fn registrar_chamada(&mut self, js: &str, faixa: Faixa) {
        if let Some(d) = self
            .funcao_atual
            .as_ref()
            .and_then(|f| self.dependencias.get_mut(f))
        {
            d.chamadas.insert(js.to_owned());
        } else {
            self.chamadas_no_topo
                .push((js.to_owned(), faixa, self.globais_prontas.clone()));
        }
    }

    fn nativa(
        &mut self,
        e: &Expr,
        nome: &Nome,
        nativa: FuncaoNativa,
        args: &[Expr],
    ) -> Option<Tipo> {
        self.saida.nativas.insert(nome.span.inicio.byte, nativa);
        let (min, max) = match nativa {
            FuncaoNativa::Escreva => (0, usize::MAX),
            FuncaoNativa::Leia => (0, 1),
            FuncaoNativa::Limpe => (0, 0),
            FuncaoNativa::Adicione | FuncaoNativa::Botao | FuncaoNativa::Guarde => (2, 2),
            FuncaoNativa::Preveja | FuncaoNativa::Agrupe | FuncaoNativa::Encontre => (2, 2),
            FuncaoNativa::Busque | FuncaoNativa::Pergunte | FuncaoNativa::Resuma => (1, 2),
            FuncaoNativa::Filtre | FuncaoNativa::Escolha | FuncaoNativa::Exporte => (2, 2),
            FuncaoNativa::Inclua | FuncaoNativa::Junte => (3, 3),
            FuncaoNativa::Ordene | FuncaoNativa::Compare => (2, 3),
            FuncaoNativa::Complete => (1, 3),
            FuncaoNativa::Calcule => (2, 4),
            FuncaoNativa::Rode => (1, usize::MAX),
            _ => (1, 1),
        };
        let mut tipos = Vec::new();
        for (i, a) in args.iter().enumerate() {
            if nativa == FuncaoNativa::Botao && i == 1 {
                self.acao_do_botao(a);
                tipos.push(Tipo::Desconhecido);
            } else {
                tipos.push(self.expr(a));
            }
        }
        if args.len() < min || args.len() > max {
            let esperado = if min == max {
                min.to_string()
            } else {
                format!("{min}-{max}")
            };
            self.erro_quantidade(e.span, &nome.texto, &esperado, args.len());
        }
        let primeiro = tipos.first().copied().unwrap_or(Tipo::Desconhecido);
        let serve = match nativa {
            FuncaoNativa::Tamanho => {
                matches!(primeiro, Tipo::Lista | Tipo::Texto | Tipo::Desconhecido)
            }
            FuncaoNativa::Adicione
            | FuncaoNativa::Treine
            | FuncaoNativa::Agrupe
            | FuncaoNativa::Trate
            | FuncaoNativa::Complete
            | FuncaoNativa::Filtre
            | FuncaoNativa::Escolha
            | FuncaoNativa::Inclua
            | FuncaoNativa::Ordene
            | FuncaoNativa::Junte
            | FuncaoNativa::Resuma
            | FuncaoNativa::Compare
            | FuncaoNativa::Mostre => {
                matches!(primeiro, Tipo::Lista | Tipo::Desconhecido)
            }
            FuncaoNativa::Numero => {
                matches!(primeiro, Tipo::Texto | Tipo::Numero | Tipo::Desconhecido)
            }
            _ => true,
        };
        if !serve {
            self.erro_operador(args[0].span, &nome.texto, primeiro, None);
        }
        if nativa.espera() {
            if let Some(d) = self
                .funcao_atual
                .as_ref()
                .and_then(|f| self.dependencias.get_mut(f))
            {
                d.le = true;
            }
        }
        match nativa {
            FuncaoNativa::Leia | FuncaoNativa::Texto | FuncaoNativa::Pergunte => Some(Tipo::Texto),
            FuncaoNativa::Busque
            | FuncaoNativa::Treine
            | FuncaoNativa::Preveja
            | FuncaoNativa::Calcule
            | FuncaoNativa::Rode => Some(Tipo::Desconhecido),
            FuncaoNativa::Numero | FuncaoNativa::Tamanho | FuncaoNativa::Acerto => {
                Some(Tipo::Numero)
            }
            FuncaoNativa::Abra
            | FuncaoNativa::Agrupe
            | FuncaoNativa::Encontre
            | FuncaoNativa::Trate
            | FuncaoNativa::Complete
            | FuncaoNativa::Filtre
            | FuncaoNativa::Escolha
            | FuncaoNativa::Inclua
            | FuncaoNativa::Ordene
            | FuncaoNativa::Junte
            | FuncaoNativa::Resuma
            | FuncaoNativa::Compare => Some(Tipo::Lista),
            _ => None,
        }
    }

    /// The second value of `botão` is the name of a function, without parentheses.
    fn acao_do_botao(&mut self, a: &Expr) {
        if let ExprKind::Ident(nome) = &a.kind {
            if let Some(info) = self.funcoes.get(nome).cloned() {
                self.saida.nomes.insert(a.span.inicio.byte, info.js.clone());
                if info.params > 0 {
                    self.erro_quantidade(a.span, nome, &info.params.to_string(), 0);
                }
                return;
            }
        }
        let titulo = self.t(
            "O botão precisa do nome de uma função",
            "The button needs the name of a function",
            "El botón necesita el nombre de una función",
        );
        let msg = self.t(
            "Crie uma função e escreva só o nome dela: `botão(\"Somar\" somar)`.",
            "Create a function and write only its name: `button(\"Add\" add_one)`.",
            "Crea una función y escribe solo su nombre: `botón(\"Sumar\" sumar)`.",
        );
        self.erro("PTG-0213", a.span, titulo, msg);
    }

    fn erro_quantidade(&mut self, faixa: Faixa, nome: &str, esperado: &str, recebido: usize) {
        let titulo = self.t(
            "Quantidade de valores diferente",
            "Different number of values",
            "Cantidad de valores diferente",
        );
        let msg = self.msg(
            format!("`{nome}` usa {esperado} valor(es), mas recebeu {recebido}."),
            format!("`{nome}` uses {esperado} value(s), but got {recebido}."),
            format!("`{nome}` usa {esperado} valor(es), pero recibió {recebido}."),
        );
        self.erro("PTG-0204", faixa, titulo, msg);
    }

    fn erro_nome(&mut self, nome: &Nome, chamada: bool) {
        let texto = &nome.texto;
        let titulo = self.t(
            "Este nome ainda não existe",
            "This name does not exist yet",
            "Este nombre todavía no existe",
        );
        if !chamada && self.funcoes.contains_key(texto) {
            let msg = self.msg(
                format!("`{texto}` é uma função. Para usar, escreva `{texto}()`."),
                format!("`{texto}` is a function. To use it, write `{texto}()`."),
                format!("`{texto}` es una función. Para usarla, escribe `{texto}()`."),
            );
            self.erro("PTG-0211", nome.span, titulo, msg);
            return;
        }
        let msg = self.msg(
            format!("Não encontramos `{texto}`. Crie o nome antes de usar ou confira a escrita."),
            format!(
                "We could not find `{texto}`. Create it before using it, or check the spelling."
            ),
            format!("No encontramos `{texto}`. Créalo antes de usarlo o revisa la escritura."),
        );
        let mut d = Diagnostico::erro("PTG-0301", nome.span, titulo, msg);
        if let Some(parecido) = self.parecido(texto, chamada) {
            d = d.com_sugestao(self.msg(
                format!("Você quis dizer `{parecido}`?"),
                format!("Did you mean `{parecido}`?"),
                format!("¿Quisiste decir `{parecido}`?"),
            ));
        }
        self.saida.diagnosticos.push(d);
    }

    /// Finds the closest known name, or the same function in another language.
    fn parecido(&self, nome: &str, chamada: bool) -> Option<String> {
        if chamada {
            for outro in [Idioma::Pt, Idioma::En, Idioma::Es] {
                if let Some(n) = FuncaoNativa::buscar(outro, nome) {
                    return Some(n.grafia(self.idioma).to_owned());
                }
            }
        }
        let mut nomes: Vec<String> = Vec::new();
        if chamada {
            nomes.extend(self.funcoes.keys().cloned());
            nomes.extend(
                FuncaoNativa::TODAS
                    .iter()
                    .map(|n| n.grafia(self.idioma).to_owned()),
            );
        } else {
            nomes.extend(self.escopos.iter().flat_map(|e| e.keys().cloned()));
        }
        let procurado = dobrar_acentos(nome).to_lowercase();
        let limite = if procurado.chars().count() < 5 { 1 } else { 2 };
        nomes
            .into_iter()
            .map(|n| (distancia(&procurado, &dobrar_acentos(&n).to_lowercase()), n))
            .filter(|(d, _)| *d <= limite)
            .min()
            .map(|(_, n)| n)
    }

    /// A function depends on everything needed by the functions it calls.
    fn propagar_dependencias(&mut self) {
        loop {
            let mut mudou = false;
            let nomes: Vec<String> = self.dependencias.keys().cloned().collect();
            for nome in nomes {
                let chamadas = self.dependencias[&nome].chamadas.clone();
                let mut globais = BTreeSet::new();
                let mut le = false;
                for c in &chamadas {
                    if let Some(d) = self.dependencias.get(c) {
                        globais.extend(d.globais.iter().cloned());
                        le |= d.le;
                    }
                }
                if let Some(d) = self.dependencias.get_mut(&nome) {
                    let antes = (d.globais.len(), d.le);
                    d.globais.extend(globais);
                    d.le |= le;
                    mudou |= antes != (d.globais.len(), d.le);
                }
            }
            if !mudou {
                break;
            }
        }
        self.saida.assincronas = self
            .dependencias
            .iter()
            .filter(|(_, d)| d.le)
            .map(|(n, _)| n.clone())
            .collect();
    }

    /// Finds calls that would use a global before the line that creates it.
    fn conferir_ordem(&mut self) {
        for (js, faixa, prontas) in std::mem::take(&mut self.chamadas_no_topo) {
            let falta = self
                .dependencias
                .get(&js)
                .and_then(|d| d.globais.iter().find(|g| !prontas.contains(*g)).cloned());
            if let Some(g) = falta {
                let g = g.split('$').next().unwrap_or_default().to_owned();
                let titulo = self.t(
                    "A função usa um nome que ainda não existe",
                    "The function uses a name that does not exist yet",
                    "La función usa un nombre que todavía no existe",
                );
                let msg = self.msg(
                    format!("Crie `{g}` em uma linha acima desta chamada."),
                    format!("Create `{g}` on a line above this call."),
                    format!("Crea `{g}` en una línea arriba de esta llamada."),
                );
                self.erro("PTG-0301", faixa, titulo, msg);
            }
        }
    }
}

/// Counts, for each name, how many times it gets a value and how many without `variável`.
fn contar(vezes: &mut BTreeMap<String, (usize, usize)>, nome: &Nome, troca: bool) {
    let v = vezes.entry(nome.texto.clone()).or_default();
    v.0 += 1;
    v.1 += usize::from(troca);
}

fn contar_trocas(itens: &[Instrucao], vezes: &mut BTreeMap<String, (usize, usize)>) {
    for i in itens {
        match &i.kind {
            InstrucaoKind::Atribuicao {
                nome, indice: None, ..
            } => contar(vezes, nome, true),
            InstrucaoKind::DeclVar { nome, .. } => contar(vezes, nome, false),
            InstrucaoKind::Se { entao, senao, .. } => {
                contar_trocas(entao, vezes);
                contar_trocas(senao.as_deref().unwrap_or_default(), vezes);
            }
            InstrucaoKind::Para { nome, corpo, .. } => {
                contar(vezes, nome, false);
                contar_trocas(corpo, vezes);
            }
            InstrucaoKind::Enquanto { corpo, .. } | InstrucaoKind::Repita { corpo, .. } => {
                contar_trocas(corpo, vezes);
            }
            _ => {}
        }
    }
}

/// True when the lines after the block never run because of it.
fn sai_do_bloco(itens: &[Instrucao]) -> bool {
    itens.iter().any(|i| {
        matches!(
            i.kind,
            InstrucaoKind::Retorne(_) | InstrucaoKind::Pare | InstrucaoKind::Continue
        )
    })
}

fn algum(itens: &[Instrucao], teste: &dyn Fn(&InstrucaoKind) -> bool, em_lacos: bool) -> bool {
    itens.iter().any(|i| {
        teste(&i.kind)
            || match &i.kind {
                InstrucaoKind::Se { entao, senao, .. } => {
                    algum(entao, teste, em_lacos)
                        || algum(senao.as_deref().unwrap_or_default(), teste, em_lacos)
                }
                InstrucaoKind::Enquanto { corpo, .. }
                | InstrucaoKind::Repita { corpo, .. }
                | InstrucaoKind::Para { corpo, .. } => em_lacos && algum(corpo, teste, em_lacos),
                _ => false,
            }
    })
}

fn devolve_valor(itens: &[Instrucao]) -> bool {
    algum(
        itens,
        &|k| matches!(k, InstrucaoKind::Retorne(Some(_))),
        true,
    )
}

fn sempre_devolve(itens: &[Instrucao]) -> bool {
    itens.iter().any(|i| match &i.kind {
        InstrucaoKind::Retorne(Some(_)) => true,
        InstrucaoKind::Se {
            entao,
            senao: Some(s),
            ..
        } => sempre_devolve(entao) && sempre_devolve(s),
        // `enquanto verdadeiro` only ends with `retorne` or `pare`.
        InstrucaoKind::Enquanto { condicao, corpo } => {
            condicao.kind == ExprKind::Logico(true)
                && !algum(corpo, &|k| matches!(k, InstrucaoKind::Pare), false)
        }
        _ => false,
    })
}

/// Edit distance, used to suggest the right spelling.
fn distancia(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut linha: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut diagonal = linha[0];
        linha[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let troca = diagonal + usize::from(ca != *cb);
            diagonal = linha[j + 1];
            linha[j + 1] = troca.min(linha[j] + 1).min(diagonal + 1);
        }
    }
    linha[b.len()]
}

/// JavaScript words that cannot be used as names.
fn eh_reservada_js(nome: &str) -> bool {
    const PALAVRAS: &str = " await break case catch class const continue debugger default delete do \
        else enum export extends false finally for function if import in instanceof new null return \
        super switch this throw true try typeof var void while with yield let static implements \
        interface package private protected public arguments eval undefined ";
    PALAVRAS.split_whitespace().any(|p| p == nome)
}

#[cfg(test)]
mod tests {
    use crate::verificar;

    fn codigos(src: &str) -> Vec<&'static str> {
        verificar(src).1.iter().map(|d| d.codigo).collect()
    }

    #[test]
    fn finds_type_mistakes_without_annotations() {
        assert_eq!(
            codigos("constante idade = \"23\"\nescreva(idade + 1)\n"),
            ["PTG-0203"]
        );
        assert_eq!(codigos("se 1\n    escreva(1)\n"), ["PTG-0202"]);
        assert_eq!(codigos("para i em 5\n    escreva(i)\n"), ["PTG-0206"]);
        assert_eq!(
            codigos("constante l = [1]\nescreva(l[\"a\"])\n"),
            ["PTG-0207"]
        );
        assert_eq!(codigos("escreva(tamanho(5))\n"), ["PTG-0203"]);
        assert_eq!(codigos("constante x = escreva(1)\n"), ["PTG-0212"]);
    }

    #[test]
    fn a_variable_can_change_type() {
        let src = "variável idade = leia(\"Idade?\")\nidade = número(idade)\nescreva(idade + 1)\n";
        assert!(codigos(src).is_empty(), "{:?}", codigos(src));
    }

    #[test]
    fn finds_name_mistakes_and_suggests() {
        let (_, d) = verificar("constante pontos = 1\nescreva(ponto)\nprint(1)\n");
        assert_eq!(d.len(), 2);
        assert!(d[0].sugestao.as_deref().unwrap_or("").contains("`pontos`"));
        assert!(d[1].sugestao.as_deref().unwrap_or("").contains("`escreva`"));
        assert_eq!(codigos("constante x = 1\nx = 2\n"), ["PTG-0302"]);
        assert_eq!(codigos("variável x = 1\nvariável x = 2\n"), ["PTG-0303"]);
        assert_eq!(
            codigos("variável f = 1\nfunção f()\n    escreva(1)\n"),
            ["PTG-0303"]
        );
        assert_eq!(
            codigos("função escreva(a)\n    escreva(a)\n").first(),
            Some(&"PTG-0303")
        );
        assert_eq!(
            codigos("função principal(a)\n    escreva(a)\n"),
            ["PTG-0304"]
        );
    }

    #[test]
    fn finds_global_used_before_creation() {
        let src = "função mostra()\n    escreva(x)\nmostra()\nvariável x = 1\n";
        assert_eq!(codigos(src), ["PTG-0301"]);
        let certo = "função mostra()\n    escreva(x)\nvariável x = 1\nmostra()\n";
        assert!(codigos(certo).is_empty());
    }

    #[test]
    fn return_paths() {
        assert_eq!(
            codigos("função f(x)\n    se x > 0\n        retorne 1\nf(1)\n"),
            ["PTG-0205"]
        );
        assert!(
            codigos("função f()\n    enquanto verdadeiro\n        retorne 1\nescreva(f())\n")
                .is_empty()
        );
        assert_eq!(
            codigos("função f()\n    enquanto verdadeiro\n        se 1 > 0\n            pare\n        retorne 1\nf()\n"),
            ["PTG-0205"]
        );
    }

    #[test]
    fn a_value_creates_the_name() {
        assert!(codigos("x = 1\nx = x + 1\nescreva x\n").is_empty());
        assert_eq!(codigos("x = x + 1\n"), ["PTG-0301"]);
        assert_eq!(codigos("lista[0] = 1\n"), ["PTG-0301"]);
        // The type is still known when the name gets one single value.
        assert_eq!(codigos("x = \"a\"\nescreva x - 1\n"), ["PTG-0203"]);
        assert_eq!(
            codigos("se verdadeiro\n    x = \"a\"\nescreva x - 1\n"),
            ["PTG-0203"]
        );
        assert_eq!(
            codigos("função f\n    y = 1\n    escreva y\nf\nescreva y\n"),
            ["PTG-0301"]
        );
        assert_eq!(codigos("função f\n    escreva x\nf\nx = 1\n"), ["PTG-0301"]);
        assert_eq!(codigos("função f\n    limpe\nf = 1\n"), ["PTG-0303"]);
    }

    #[test]
    fn a_new_name_that_looks_like_a_mistake_gives_a_warning() {
        let (_, d) = verificar("total = 1\ntotl = 2\nescreva total\n");
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].codigo, "PTG-0305");
        assert!(!d[0].eh_erro());
        assert!(codigos("nota1 = 1\nnota2 = 2\nescreva nota1 nota2\n").is_empty());
    }

    #[test]
    fn button_needs_a_function() {
        assert!(codigos("função a()\n    limpe()\nbotão(\"A\" a)\n").is_empty());
        assert_eq!(codigos("botão(\"A\" 1)\n"), ["PTG-0213"]);
    }
}
