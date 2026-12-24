//! Deterministic generator of readable JavaScript modules with source maps.
//! Gerador de módulos JavaScript legíveis, com o código original nos comentários.

use crate::ast::{
    Expr, ExprKind, Funcao, Instrucao, InstrucaoKind, Item, Nome, OpBinario, OpUnario, ParteTexto,
    Programa,
};
use crate::diagnostico::escapar_json;
use crate::idioma::FuncaoNativa;
use crate::mapa_fonte::{gerar_mapa_fonte, MapeamentoLinha};
use crate::semantica::{ResultadoSemantica, Tipo};

/// Where the generated code runs. It is chosen by the end of the file name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Destino {
    /// `nome.ptg`: program for the terminal.
    #[default]
    Programa,
    /// `nome.web.ptg`: page for the browser.
    Web,
    /// `nome.api.ptg`: each function answers on `/api/nome/função`.
    Api,
    /// `nome.webhook.ptg`: each function receives signed events.
    Webhook,
    /// `nome.mcp.ptg`: each function is a tool for AI assistants.
    Mcp,
}

impl Destino {
    /// All targets.
    pub const TODOS: [Destino; 5] = [
        Destino::Programa,
        Destino::Web,
        Destino::Api,
        Destino::Webhook,
        Destino::Mcp,
    ];

    /// Short name used in file endings and in `portugues.toml`.
    pub fn nome(self) -> &'static str {
        match self {
            Destino::Programa => "programa",
            Destino::Web => "web",
            Destino::Api => "api",
            Destino::Webhook => "webhook",
            Destino::Mcp => "mcp",
        }
    }

    /// Reads a target name. `backend` is kept as an old name for `programa`.
    pub fn de_texto(s: &str) -> Option<Self> {
        let s = s.trim().to_ascii_lowercase();
        if s == "backend" {
            return Some(Destino::Programa);
        }
        Self::TODOS.into_iter().find(|d| d.nome() == s)
    }

    /// True when the functions are called by a server, and not by the file itself.
    pub fn exporta_funcoes(self) -> bool {
        matches!(self, Destino::Api | Destino::Webhook | Destino::Mcp)
    }
}

/// Paths written inside the generated files.
#[derive(Debug, Clone, Copy)]
pub struct Opcoes<'a> {
    /// Name shown in comments and errors, for example `loja.web.ptg`.
    pub arquivo: &'a str,
    /// Path from the generated file to the `.ptg` copy, used by the source map.
    pub fonte: &'a str,
    /// Generated file name.
    pub arquivo_js: &'a str,
    /// Path from the generated file to the runtime.
    pub runtime: &'a str,
    /// Where the code runs.
    pub destino: Destino,
}

/// Generated module and its source map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodigoGerado {
    /// JavaScript module.
    pub codigo_js: String,
    /// ECMA-426 source map.
    pub mapa_fonte: String,
}

/// Generates the JavaScript module.
pub fn gerar_js(programa: &Programa, sem: &ResultadoSemantica, op: &Opcoes) -> CodigoGerado {
    let mut g = Gerador {
        sem,
        arquivo: uma_linha(op.arquivo),
        linhas: Vec::new(),
        mapeamentos: Vec::new(),
        nivel: 0,
        contador: 0,
    };
    let versao = env!("CARGO_PKG_VERSION");
    let arquivo = g.arquivo.clone();
    g.linha(&format!(
        "// Gerado por ptg {versao} a partir de {arquivo}. Edite o arquivo .ptg, não este."
    ));
    g.linha(&format!(
        "import {{ ptg }} from {};",
        escapar_json(op.runtime)
    ));
    g.linha("");
    g.linha(&format!(
        "const $ = ptg({}, {}, {});",
        escapar_json(programa.idioma.codigo()),
        escapar_json(op.arquivo),
        escapar_json(op.destino.nome())
    ));

    g.antecipar("");

    let mut exportadas = Vec::new();
    let mut principal = None;
    for item in &programa.itens {
        match item {
            Item::Funcao(f) => {
                g.linha("");
                g.funcao(f);
                if f.eh_principal {
                    principal = Some(g.chamar(&g.nome(&f.nome), &[]));
                } else {
                    exportadas.push(f);
                }
            }
            Item::Instrucao(i) => g.instrucao(i),
        }
    }
    if op.destino.exporta_funcoes() {
        g.linha("");
        g.linha("export const $funcoes = {");
        for f in exportadas {
            let params: Vec<String> = f.params.iter().map(|p| escapar_json(&p.texto)).collect();
            let descricao = f.descricao.as_deref().unwrap_or(&f.nome.texto);
            let texto = format!(
                "  {}: {{ executar: {}, parametros: [{}], descricao: {} }},",
                escapar_json(&f.nome.texto),
                g.nome(&f.nome),
                params.join(", "),
                escapar_json(descricao)
            );
            g.linha(&texto);
        }
        g.linha("};");
        g.linha("export const $explicar = $.explicar;");
    } else if let Some(chamada) = principal {
        g.linha("");
        g.linha(&format!("{chamada};"));
    }
    g.linha(&format!(
        "//# sourceMappingURL={}.map",
        codificar_url(op.arquivo_js)
    ));

    CodigoGerado {
        mapa_fonte: gerar_mapa_fonte(op.arquivo_js, op.fonte, g.linhas.len(), &g.mapeamentos),
        codigo_js: format!("{}\n", g.linhas.join("\n")),
    }
}

/// Keeps a comment in one line. JavaScript also ends lines at U+2028 and U+2029.
fn uma_linha(s: &str) -> String {
    s.replace(['\r', '\n', '\u{2028}', '\u{2029}'], " ")
}

/// Percent-encodes everything outside the safe characters of a URL path.
pub fn codificar_url(s: &str) -> String {
    s.bytes().fold(String::new(), |mut out, b| {
        if b.is_ascii_alphanumeric() || b"-_.~/".contains(&b) {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
        out
    })
}

struct Gerador<'a> {
    sem: &'a ResultadoSemantica,
    arquivo: String,
    linhas: Vec<String>,
    mapeamentos: Vec<MapeamentoLinha>,
    nivel: usize,
    contador: usize,
}

impl Gerador<'_> {
    fn linha(&mut self, texto: &str) {
        let recuo = if texto.is_empty() { 0 } else { self.nivel };
        self.linhas.push(format!("{}{texto}", "  ".repeat(recuo)));
    }

    /// Writes a line linked to its place in the `.ptg` file.
    fn ligada(&mut self, i: &Instrucao, texto: &str) {
        self.mapear(i.span.inicio.linha, i.span.inicio.coluna);
        self.linha(texto);
    }

    fn mapear(&mut self, linha: usize, coluna: usize) {
        self.mapeamentos.push(MapeamentoLinha {
            linha_gerada: self.linhas.len(),
            linha_fonte: linha.saturating_sub(1),
            coluna_fonte: coluna.saturating_sub(1),
        });
    }

    fn nome(&self, n: &Nome) -> String {
        self.nome_em(n.span.inicio.byte, &n.texto)
    }

    fn nome_em(&self, byte: usize, texto: &str) -> String {
        self.sem
            .nomes
            .get(&byte)
            .cloned()
            .unwrap_or_else(|| texto.to_owned())
    }

    /// Value of a name. When it may not exist yet, the runtime checks it.
    fn valor_de(&self, byte: usize, texto: &str, linha: usize) -> String {
        let js = self.nome_em(byte, texto);
        if self.sem.incertos.contains(&byte) {
            format!("$.pronto({js}, {}, {linha})", escapar_json(texto))
        } else {
            js
        }
    }

    fn chamar(&self, js: &str, args: &[String]) -> String {
        let chamada = format!("{js}({})", args.join(", "));
        if self.sem.assincronas.contains(js) {
            format!("(await {chamada})")
        } else {
            chamada
        }
    }

    fn funcao(&mut self, f: &Funcao) {
        let nome = self.nome(&f.nome);
        let params: Vec<String> = f.params.iter().map(|p| self.nome(p)).collect();
        let espera = if self.sem.assincronas.contains(&nome) {
            "async "
        } else {
            ""
        };
        self.mapear(f.span.inicio.linha, f.span.inicio.coluna);
        self.linha(&format!(
            "{espera}function {nome}({}) {{",
            params.join(", ")
        ));
        self.nivel += 1;
        self.antecipar(&nome);
        self.nivel -= 1;
        self.bloco(&f.corpo);
        self.linha("}");
    }

    /// Names created inside a block are declared before it, so they are visible after it.
    fn antecipar(&mut self, dono: &str) {
        if let Some(nomes) = self.sem.antecipados.get(dono) {
            let js = format!("let {};", nomes.join(", "));
            self.linha(&js);
        }
    }

    fn bloco(&mut self, itens: &[Instrucao]) {
        self.nivel += 1;
        for i in itens {
            self.instrucao(i);
        }
        self.nivel -= 1;
    }

    fn instrucao(&mut self, i: &Instrucao) {
        let origem = format!(
            "// {}:{} │ {}",
            self.arquivo,
            i.span.inicio.linha,
            uma_linha(&i.texto_origem)
        );
        self.linha(&origem);
        match &i.kind {
            InstrucaoKind::DeclVar {
                mutavel,
                nome,
                valor,
            } => {
                let palavra = if *mutavel { "let" } else { "const" };
                let js = format!("{palavra} {} = {};", self.nome(nome), self.expr(valor));
                self.ligada(i, &js);
            }
            InstrucaoKind::Atribuicao {
                nome,
                indice,
                valor,
            } => {
                let (n, v) = (self.nome(nome), self.expr(valor));
                let js = match indice {
                    Some(p) => {
                        let l = nome.span.inicio.linha;
                        let n = self.valor_de(nome.span.inicio.byte, &nome.texto, l);
                        format!("$.trocar({n}, {}, {v}, {l});", self.expr(p))
                    }
                    None if self.sem.criacoes.contains(&nome.span.inicio.byte) => {
                        format!("let {n} = {v};")
                    }
                    None => format!("{n} = {v};"),
                };
                self.ligada(i, &js);
            }
            InstrucaoKind::Retorne(Some(e)) => {
                let js = format!("return {};", self.expr(e));
                self.ligada(i, &js);
            }
            InstrucaoKind::Retorne(None) => self.ligada(i, "return;"),
            InstrucaoKind::Pare => self.ligada(i, "break;"),
            InstrucaoKind::Continue => self.ligada(i, "continue;"),
            InstrucaoKind::Se {
                condicao,
                entao,
                senao,
            } => {
                let js = format!("if ({}) {{", self.logico(condicao));
                self.ligada(i, &js);
                self.bloco(entao);
                if let Some(s) = senao {
                    self.linha("} else {");
                    self.bloco(s);
                }
                self.linha("}");
            }
            InstrucaoKind::Enquanto { condicao, corpo } => {
                let js = format!("while ({}) {{", self.logico(condicao));
                self.ligada(i, &js);
                self.bloco(corpo);
                self.linha("}");
            }
            InstrucaoKind::Repita { vezes, corpo } => {
                self.contador += 1;
                let (c, l) = (self.contador, i.span.inicio.linha);
                let js = format!(
                    "for (let $i{c} = 1, $fim{c} = $.contagem({}, {l}); $i{c} <= $fim{c}; $i{c}++) {{",
                    self.expr(vezes)
                );
                self.ligada(i, &js);
                self.bloco(corpo);
                self.linha("}");
            }
            InstrucaoKind::Para {
                nome,
                inicio,
                fim,
                corpo,
            } => {
                let n = self.nome(nome);
                let l = i.span.inicio.linha;
                let js = match fim {
                    // The counter is separate, so changing `n` never breaks the loop.
                    Some(f) => {
                        self.contador += 1;
                        let c = self.contador;
                        format!(
                            "for (let $i{c} = $.contagem({}, {l}), $fim{c} = $.contagem({}, {l}); $i{c} <= $fim{c}; $i{c}++) {{",
                            self.expr(inicio),
                            self.expr(f)
                        )
                    }
                    None => format!("for (let {n} of $.itens({}, {l})) {{", self.expr(inicio)),
                };
                self.ligada(i, &js);
                if fim.is_some() {
                    let js = format!("  let {n} = $i{};", self.contador);
                    self.linha(&js);
                }
                self.bloco(corpo);
                self.linha("}");
            }
            InstrucaoKind::Expressao(e) => {
                let js = format!("{};", self.expr(e));
                self.ligada(i, &js);
            }
        }
    }

    fn tipo(&self, e: &Expr) -> Tipo {
        self.sem
            .tipos
            .get(&e.id)
            .copied()
            .unwrap_or(Tipo::Desconhecido)
    }

    /// Expression that must be true or false. Unknown values are checked when running.
    fn logico(&self, e: &Expr) -> String {
        let js = self.expr(e);
        if self.tipo(e) == Tipo::Logico {
            js
        } else {
            format!("$.logico({js}, {})", e.span.inicio.linha)
        }
    }

    fn expr(&self, e: &Expr) -> String {
        let linha = e.span.inicio.linha;
        match &e.kind {
            ExprKind::Inteiro(v) => v.to_string(),
            ExprKind::Real(v) => format!("{v:?}"),
            ExprKind::Texto(s) => escapar_json(s),
            ExprKind::Logico(b) => b.to_string(),
            ExprKind::Ident(n) => self.valor_de(e.span.inicio.byte, n, linha),
            ExprKind::TextoInterpolado(partes) => {
                let mut js = String::from("`");
                for p in partes {
                    match p {
                        ParteTexto::Literal(s) => js.push_str(&escapar_modelo(s)),
                        ParteTexto::Expr(e) => {
                            js.push_str(&format!("${{$.texto({})}}", self.expr(e)));
                        }
                    }
                }
                js.push('`');
                js
            }
            ExprKind::Lista(itens) => format!("[{}]", self.varias(itens).join(", ")),
            ExprKind::Unario { op, expr } => match op {
                OpUnario::Neg => match &expr.kind {
                    ExprKind::Inteiro(v) if *v != 0 => format!("(-{v})"),
                    ExprKind::Real(v) => format!("(-{v:?})"),
                    _ => format!("$.negativo({}, {linha})", self.expr(expr)),
                },
                OpUnario::Nao => format!("(!{})", self.logico(expr)),
            },
            ExprKind::Binario { op, esq, dir } => self.binario(*op, esq, dir, linha),
            ExprKind::Indice { alvo, indice } => format!(
                "$.item({}, {}, {linha})",
                self.expr(alvo),
                self.expr(indice)
            ),
            ExprKind::Chamada { nome, args } => {
                let mut js = self.varias(args);
                let Some(nativa) = self.sem.nativas.get(&nome.span.inicio.byte) else {
                    return self.chamar(&self.nome(nome), &js);
                };
                let (funcao, minimo, com_linha) = match nativa {
                    FuncaoNativa::Escreva => ("escreva", 0, false),
                    FuncaoNativa::Titulo => ("titulo", 0, false),
                    FuncaoNativa::Texto => ("texto", 0, false),
                    FuncaoNativa::Limpe => ("limpe", 0, false),
                    FuncaoNativa::Leia => ("leia", 1, true),
                    FuncaoNativa::Numero => ("numero", 1, true),
                    FuncaoNativa::Tamanho => ("tamanho", 1, true),
                    FuncaoNativa::Adicione => ("adicione", 2, true),
                    FuncaoNativa::Botao => ("botao", 2, true),
                    FuncaoNativa::Guarde => ("guarde", 2, true),
                    FuncaoNativa::Busque => ("busque", 2, true),
                    FuncaoNativa::Abra => ("abra", 1, true),
                    FuncaoNativa::Treine => ("treine", 1, true),
                    FuncaoNativa::Preveja => ("preveja", 2, true),
                    FuncaoNativa::Acerto => ("acerto", 1, true),
                    FuncaoNativa::Agrupe => ("agrupe", 2, true),
                    FuncaoNativa::Pergunte => ("pergunte", 2, true),
                    FuncaoNativa::Encontre => ("encontre", 2, true),
                    FuncaoNativa::Trate => ("trate", 1, true),
                    FuncaoNativa::Complete => ("complete", 3, true),
                    FuncaoNativa::Filtre => ("filtre", 2, true),
                    FuncaoNativa::Escolha => ("escolha", 2, true),
                    FuncaoNativa::Inclua => ("inclua", 3, true),
                    FuncaoNativa::Ordene => ("ordene", 3, true),
                    FuncaoNativa::Junte => ("junte", 3, true),
                    FuncaoNativa::Resuma => ("resuma", 2, true),
                    FuncaoNativa::Calcule => ("calcule", 4, true),
                    FuncaoNativa::Compare => ("compare", 3, true),
                    FuncaoNativa::Mostre => ("mostre", 1, true),
                    FuncaoNativa::Exporte => ("exporte", 2, true),
                    FuncaoNativa::Rode => ("rode", 2, true),
                };
                // Everything after the name of the file goes to its function.
                if *nativa == FuncaoNativa::Rode && !js.is_empty() {
                    let valores = js.split_off(1);
                    js.push(format!("[{}]", valores.join(", ")));
                }
                // Optional values that were left out, so the line is always the last one.
                while js.len() < minimo {
                    js.push("undefined".to_owned());
                }
                if com_linha {
                    js.push(linha.to_string());
                }
                if nativa.espera() {
                    return format!("(await $.{funcao}({}))", js.join(", "));
                }
                format!("$.{funcao}({})", js.join(", "))
            }
        }
    }

    fn varias(&self, itens: &[Expr]) -> Vec<String> {
        itens.iter().map(|i| self.expr(i)).collect()
    }

    fn binario(&self, op: OpBinario, esq: &Expr, dir: &Expr, linha: usize) -> String {
        let (ta, tb) = (self.tipo(esq), self.tipo(dir));
        let simples = ta == tb && matches!(ta, Tipo::Numero | Tipo::Texto | Tipo::Logico);
        let numeros = simples && ta == Tipo::Numero;
        let (direto, funcao) = match op {
            OpBinario::E | OpBinario::Ou => {
                let js = if op == OpBinario::E { "&&" } else { "||" };
                return format!("({} {js} {})", self.logico(esq), self.logico(dir));
            }
            OpBinario::Igual => (simples.then_some("==="), "igual"),
            OpBinario::Diferente => (simples.then_some("!=="), "diferente"),
            OpBinario::Menor => (numeros.then_some("<"), "menor"),
            OpBinario::MenorIgual => (numeros.then_some("<="), "menorIgual"),
            OpBinario::Maior => (numeros.then_some(">"), "maior"),
            OpBinario::MaiorIgual => (numeros.then_some(">="), "maiorIgual"),
            OpBinario::Soma => ((simples && ta == Tipo::Texto).then_some("+"), "soma"),
            OpBinario::Sub => (None, "subtrai"),
            OpBinario::Mult => (None, "multiplica"),
            OpBinario::Div => (None, "divide"),
            OpBinario::Mod => (None, "resto"),
        };
        let (a, b) = (self.expr(esq), self.expr(dir));
        match direto {
            Some(js) => format!("({a} {js} {b})"),
            None => format!("$.{funcao}({a}, {b}, {linha})"),
        }
    }
}

fn escapar_modelo(s: &str) -> String {
    s.chars().fold(String::new(), |mut out, c| {
        match c {
            '\\' | '`' | '$' => {
                out.push('\\');
                out.push(c);
            }
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            c => out.push(c),
        }
        out
    })
}
