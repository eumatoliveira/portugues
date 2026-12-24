//! Lexical scope resolver and static type checker for Português.
//! Resolvedor de escopos léxicos e verificador estático de tipos.

use std::collections::BTreeMap;

use crate::ast::{
    AlvoAtrib, Bloco, Expr, ExprKind, Funcao, Instrucao, InstrucaoKind, Item, OpBinario, OpUnario,
    ParteTexto, Programa, Senao, TipoAnotado,
};
use crate::diagnostico::{texto_local, Diagnostico, Faixa};
use crate::idioma::{FuncaoNativa, Idioma, TipoNativo};

/// Canonical static types in the MVP compiler.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tipo {
    /// Integer (`Inteiro` / `Integer` / `Entero`).
    Inteiro,
    /// Floating-point number (`Real`).
    Real,
    /// Unicode string (`Texto` / `Text` / `Texto`).
    Texto,
    /// Boolean (`Lógico` / `Boolean` / `Lógico`).
    Logico,
    /// Dynamic list (`Lista<T>` / `List<T>` / `Lista<T>`).
    Lista(Box<Tipo>),
    /// Absence of value (`Vazio` / `Void` / `Vacío`).
    Vazio,
    /// Internal range type produced by `a..b` / `a..=b`.
    Intervalo,
    /// Poison type used to suppress cascading errors after a diagnostic.
    Desconhecido,
}

impl Tipo {
    /// Localized display name of this type.
    pub fn nome(&self, idioma: Idioma) -> String {
        match self {
            Tipo::Inteiro => TipoNativo::Inteiro.grafia(idioma).to_owned(),
            Tipo::Real => TipoNativo::Real.grafia(idioma).to_owned(),
            Tipo::Texto => TipoNativo::Texto.grafia(idioma).to_owned(),
            Tipo::Logico => TipoNativo::Logico.grafia(idioma).to_owned(),
            Tipo::Lista(t) => format!("{}<{}>", TipoNativo::Lista.grafia(idioma), t.nome(idioma)),
            Tipo::Vazio => TipoNativo::Vazio.grafia(idioma).to_owned(),
            Tipo::Intervalo => texto_local(idioma, "Intervalo", "Range", "Rango").to_owned(),
            Tipo::Desconhecido => "?".to_owned(),
        }
    }

    fn eh_numerico(&self) -> bool {
        matches!(self, Tipo::Inteiro | Tipo::Real)
    }

    fn compativel_com(&self, esperado: &Tipo) -> bool {
        if matches!(self, Tipo::Desconhecido) || matches!(esperado, Tipo::Desconhecido) {
            return true;
        }
        if self == esperado {
            return true;
        }
        // Only Inteiro -> Real implicit widening is allowed / Apenas promoção Inteiro -> Real.
        matches!((self, esperado), (Tipo::Inteiro, Tipo::Real))
            || match (self, esperado) {
                (Tipo::Lista(a), Tipo::Lista(b)) => {
                    a.as_ref() == b.as_ref()
                        || matches!(a.as_ref(), Tipo::Desconhecido)
                        || matches!(b.as_ref(), Tipo::Desconhecido)
                }
                _ => false,
            }
    }
}

/// Resolution info stored per call expression node ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InfoChamada {
    /// Call to a language built-in function.
    Nativa(FuncaoNativa),
    /// Call to a user-defined function.
    Usuario,
}

/// Output of semantic checking used by code generation.
#[derive(Debug, Clone)]
pub struct ResultadoSemantica {
    /// Inferred type per expression node ID (deterministic `BTreeMap`).
    pub tipos_expr: BTreeMap<u32, Tipo>,
    /// Call target classification per call expression node ID.
    pub chamadas: BTreeMap<u32, InfoChamada>,
    /// Diagnostics (errors/warnings).
    pub diagnosticos: Vec<Diagnostico>,
}

#[derive(Debug, Clone)]
struct SimboloVar {
    tipo: Tipo,
    mutavel: bool,
}

#[derive(Debug, Clone)]
struct AssinaturaFunc {
    params: Vec<Tipo>,
    retorno: Tipo,
}

/// Resolves scopes and verifies static types for `programa`.
/// Resolve escopos e verifica tipos estáticos para `programa`.
pub fn verificar(programa: &Programa) -> ResultadoSemantica {
    let mut checker = Checker {
        idioma: programa.idioma,
        escopos: vec![BTreeMap::new()],
        funcoes: BTreeMap::new(),
        retorno_atual: None,
        tipos_expr: BTreeMap::new(),
        chamadas: BTreeMap::new(),
        diagnosticos: Vec::new(),
    };

    // First pass: collect top-level function signatures so mutual recursion works.
    for item in &programa.itens {
        if let Item::Funcao(f) = item {
            checker.registrar_funcao(f);
        }
    }

    // Second pass: check top-level statements and function bodies.
    for item in &programa.itens {
        match item {
            Item::Funcao(f) => checker.verificar_funcao(f),
            Item::Instrucao(inst) => {
                checker.verificar_instrucao(inst);
            }
        }
    }

    ResultadoSemantica {
        tipos_expr: checker.tipos_expr,
        chamadas: checker.chamadas,
        diagnosticos: checker.diagnosticos,
    }
}

struct Checker {
    idioma: Idioma,
    escopos: Vec<BTreeMap<String, SimboloVar>>,
    funcoes: BTreeMap<String, AssinaturaFunc>,
    retorno_atual: Option<Tipo>,
    tipos_expr: BTreeMap<u32, Tipo>,
    chamadas: BTreeMap<u32, InfoChamada>,
    diagnosticos: Vec<Diagnostico>,
}

impl Checker {
    fn entrar_escopo(&mut self) {
        self.escopos.push(BTreeMap::new());
    }

    fn sair_escopo(&mut self) {
        self.escopos.pop();
    }

    fn buscar_var(&self, nome: &str) -> Option<&SimboloVar> {
        self.escopos.iter().rev().find_map(|s| s.get(nome))
    }

    fn declarar_var(&mut self, nome: String, span: Faixa, tipo: Tipo, mutavel: bool) {
        if let Some(escopo) = self.escopos.last_mut() {
            if escopo.contains_key(&nome) {
                self.diagnosticos.push(Diagnostico::erro(
                    "PTG-0303",
                    span,
                    texto_local(
                        self.idioma,
                        "Nome já declarado neste escopo",
                        "Name already declared in this scope",
                        "Nombre ya declarado en este ámbito",
                    ),
                    match self.idioma {
                        Idioma::Pt => format!("`{nome}` já existe neste bloco."),
                        Idioma::En => format!("`{nome}` already exists in this block."),
                        Idioma::Es => format!("`{nome}` ya existe en este bloque."),
                    },
                ));
                return;
            }
            escopo.insert(nome, SimboloVar { tipo, mutavel });
        }
    }

    fn resolver_tipo(&mut self, anot: &TipoAnotado) -> Tipo {
        let Some(nativo) = TipoNativo::buscar(self.idioma, &anot.nome) else {
            self.diagnosticos.push(Diagnostico::erro(
                "PTG-0104",
                anot.span,
                texto_local(
                    self.idioma,
                    "Tipo desconhecido",
                    "Unknown type",
                    "Tipo desconocido",
                ),
                match self.idioma {
                    Idioma::Pt => format!("Não conhecemos o tipo `{}`.", anot.nome),
                    Idioma::En => format!("Unknown type `{}`.", anot.nome),
                    Idioma::Es => format!("No conocemos el tipo `{}`.", anot.nome),
                },
            ));
            return Tipo::Desconhecido;
        };

        match (nativo, &anot.arg) {
            (TipoNativo::Inteiro, None) => Tipo::Inteiro,
            (TipoNativo::Real, None) => Tipo::Real,
            (TipoNativo::Texto, None) => Tipo::Texto,
            (TipoNativo::Logico, None) => Tipo::Logico,
            (TipoNativo::Vazio, None) => Tipo::Vazio,
            (TipoNativo::Lista, Some(inner)) => Tipo::Lista(Box::new(self.resolver_tipo(inner))),
            (TipoNativo::Lista, None) => {
                self.diagnosticos.push(Diagnostico::erro(
                    "PTG-0104",
                    anot.span,
                    texto_local(
                        self.idioma,
                        "Faltou o tipo dos itens da lista",
                        "Missing list element type",
                        "Falta el tipo de los elementos de la lista",
                    ),
                    texto_local(
                        self.idioma,
                        "Escreva `Lista<Tipo>`, por exemplo `Lista<Inteiro>`.",
                        "Write `List<Type>`, for example `List<Integer>`.",
                        "Escribe `Lista<Tipo>`, por ejemplo `Lista<Entero>`.",
                    ),
                ));
                Tipo::Desconhecido
            }
            (_, Some(_)) => {
                self.diagnosticos.push(Diagnostico::erro(
                    "PTG-0104",
                    anot.span,
                    texto_local(
                        self.idioma,
                        "Tipo não aceita parâmetro genérico",
                        "Type does not accept a generic parameter",
                        "El tipo no acepta parámetro genérico",
                    ),
                    texto_local(
                        self.idioma,
                        "No MVP, apenas `Lista<T>` aceita `<T>`.",
                        "In the MVP, only `List<T>` accepts `<T>`.",
                        "En el MVP, solo `Lista<T>` acepta `<T>`.",
                    ),
                ));
                Tipo::Desconhecido
            }
        }
    }

    fn registrar_funcao(&mut self, f: &Funcao) {
        if self.funcoes.contains_key(&f.nome) {
            self.diagnosticos.push(Diagnostico::erro(
                "PTG-0303",
                f.nome_span,
                texto_local(
                    self.idioma,
                    "Função já declarada",
                    "Function already declared",
                    "Función ya declarada",
                ),
                match self.idioma {
                    Idioma::Pt => format!("Já existe uma função chamada `{}`.", f.nome),
                    Idioma::En => format!("A function named `{}` already exists.", f.nome),
                    Idioma::Es => format!("Ya existe una función llamada `{}`.", f.nome),
                },
            ));
            return;
        }

        let params: Vec<Tipo> = f
            .params
            .iter()
            .map(|p| self.resolver_tipo(&p.tipo))
            .collect();
        let retorno = match &f.retorno {
            Some(t) => self.resolver_tipo(t),
            None => Tipo::Vazio,
        };

        if f.eh_principal && (!params.is_empty() || retorno != Tipo::Vazio) {
            self.diagnosticos.push(Diagnostico::erro(
                "PTG-0304",
                f.nome_span,
                texto_local(
                    self.idioma,
                    "Assinatura inválida da função principal",
                    "Invalid entry-point signature",
                    "Firma inválida de la función principal",
                ),
                texto_local(
                    self.idioma,
                    "A função `principal()` não pode receber parâmetros nem retornar valor.",
                    "The `main()` function cannot take parameters or return a value.",
                    "La función `principal()` no puede recibir parámetros ni retornar valor.",
                ),
            ));
        }

        self.funcoes
            .insert(f.nome.clone(), AssinaturaFunc { params, retorno });
    }

    fn verificar_funcao(&mut self, f: &Funcao) {
        let retorno = self
            .funcoes
            .get(&f.nome)
            .map(|s| s.retorno.clone())
            .unwrap_or(Tipo::Vazio);
        let anterior = self.retorno_atual.replace(retorno.clone());

        self.entrar_escopo();
        for p in &f.params {
            let tipo = self.resolver_tipo(&p.tipo);
            self.declarar_var(p.nome.clone(), p.nome_span, tipo, false);
        }
        let sempre_retorna = self.verificar_bloco_ret(&f.corpo);
        self.sair_escopo();

        if retorno != Tipo::Vazio && retorno != Tipo::Desconhecido && !sempre_retorna {
            self.diagnosticos.push(
                Diagnostico::erro(
                    "PTG-0205",
                    f.nome_span,
                    texto_local(
                        self.idioma,
                        "Função pode terminar sem `retorne`",
                        "Function may exit without `return`",
                        "La función puede terminar sin `retorna`",
                    ),
                    match self.idioma {
                        Idioma::Pt => format!(
                            "A função `{}` promete retornar `{}`, mas nem todos os caminhos retornam um valor.",
                            f.nome,
                            retorno.nome(self.idioma)
                        ),
                        Idioma::En => format!(
                            "Function `{}` promises to return `{}`, but not all paths return a value.",
                            f.nome,
                            retorno.nome(self.idioma)
                        ),
                        Idioma::Es => format!(
                            "La función `{}` promete retornar `{}`, pero no todos los caminos retornan un valor.",
                            f.nome,
                            retorno.nome(self.idioma)
                        ),
                    },
                ),
            );
        }

        self.retorno_atual = anterior;
    }

    fn verificar_bloco_ret(&mut self, bloco: &Bloco) -> bool {
        let mut retorna = false;
        for inst in &bloco.instrucoes {
            if self.verificar_instrucao(inst) {
                retorna = true;
            }
        }
        retorna
    }

    /// Checks a statement and returns `true` if every execution path through it returns.
    fn verificar_instrucao(&mut self, inst: &Instrucao) -> bool {
        match &inst.kind {
            InstrucaoKind::DeclVar {
                mutavel,
                nome,
                nome_span,
                tipo,
                valor,
            } => {
                let tipo_anot = tipo.as_ref().map(|t| self.resolver_tipo(t));
                let tipo_val = self.verificar_expr(valor, tipo_anot.as_ref());

                let tipo_final = match tipo_anot {
                    Some(esperado) => {
                        if !tipo_val.compativel_com(&esperado) {
                            self.erro_tipo(valor.span, &esperado, &tipo_val, &inst.texto_origem);
                        }
                        esperado
                    }
                    None => {
                        if matches!(tipo_val, Tipo::Vazio) {
                            self.diagnosticos.push(Diagnostico::erro(
                                "PTG-0201",
                                valor.span,
                                texto_local(
                                    self.idioma,
                                    "Valor vazio não pode ser guardado",
                                    "Void value cannot be stored",
                                    "No se puede guardar un valor vacío",
                                ),
                                texto_local(
                                    self.idioma,
                                    "Esta expressão não produz resultado para guardar em uma variável.",
                                    "This expression does not produce a value to store.",
                                    "Esta expresión no produce un valor para guardar.",
                                ),
                            ));
                            Tipo::Desconhecido
                        } else {
                            tipo_val
                        }
                    }
                };
                self.declarar_var(nome.clone(), *nome_span, tipo_final, *mutavel);
                false
            }
            InstrucaoKind::Atribuicao { alvo, valor } => {
                match alvo {
                    AlvoAtrib::Ident { nome, span } => {
                        let Some(sym) = self.buscar_var(nome).cloned() else {
                            self.erro_nao_declarado(nome, *span);
                            self.verificar_expr(valor, None);
                            return false;
                        };
                        if !sym.mutavel {
                            self.diagnosticos.push(
                                Diagnostico::erro(
                                    "PTG-0302",
                                    *span,
                                    texto_local(
                                        self.idioma,
                                        "Não é possível alterar uma constante",
                                        "Cannot modify a constant",
                                        "No se puede modificar una constante",
                                    ),
                                    match self.idioma {
                                        Idioma::Pt => {
                                            format!("`{nome}` foi declarada como `constante` e não pode mudar.")
                                        }
                                        Idioma::En => {
                                            format!("`{nome}` was declared as `constant` and cannot change.")
                                        }
                                        Idioma::Es => {
                                            format!("`{nome}` fue declarada como `constante` y no puede cambiar.")
                                        }
                                    },
                                )
                                .com_sugestao(texto_local(
                                    self.idioma,
                                    "Use `variável` em vez de `constante` se o valor precisar mudar.",
                                    "Use `variable` instead of `constant` if it needs to change.",
                                    "Usa `variable` en lugar de `constante` si necesita cambiar.",
                                )),
                            );
                        }
                        let tv = self.verificar_expr(valor, Some(&sym.tipo));
                        if !tv.compativel_com(&sym.tipo) {
                            self.erro_tipo(valor.span, &sym.tipo, &tv, &inst.texto_origem);
                        }
                    }
                    AlvoAtrib::Indice {
                        nome,
                        nome_span,
                        indice,
                    } => {
                        let Some(sym) = self.buscar_var(nome).cloned() else {
                            self.erro_nao_declarado(nome, *nome_span);
                            self.verificar_expr(indice, None);
                            self.verificar_expr(valor, None);
                            return false;
                        };
                        let t_idx = self.verificar_expr(indice, None);
                        if t_idx != Tipo::Inteiro && t_idx != Tipo::Desconhecido {
                            self.diagnosticos.push(Diagnostico::erro(
                                "PTG-0207",
                                indice.span,
                                texto_local(
                                    self.idioma,
                                    "Índice precisa ser `Inteiro`",
                                    "Index must be `Integer`",
                                    "El índice debe ser `Entero`",
                                ),
                                match self.idioma {
                                    Idioma::Pt => format!("Recebido: {}.", t_idx.nome(self.idioma)),
                                    Idioma::En => format!("Received: {}.", t_idx.nome(self.idioma)),
                                    Idioma::Es => format!("Recibido: {}.", t_idx.nome(self.idioma)),
                                },
                            ));
                        }
                        match sym.tipo {
                            Tipo::Lista(elem) => {
                                let tv = self.verificar_expr(valor, Some(&elem));
                                if !tv.compativel_com(&elem) {
                                    self.erro_tipo(valor.span, &elem, &tv, &inst.texto_origem);
                                }
                            }
                            Tipo::Desconhecido => {
                                self.verificar_expr(valor, None);
                            }
                            outro => {
                                self.diagnosticos.push(Diagnostico::erro(
                                    "PTG-0207",
                                    *nome_span,
                                    texto_local(
                                        self.idioma,
                                        "Valor não é uma lista",
                                        "Value is not a list",
                                        "El valor no es una lista",
                                    ),
                                    match self.idioma {
                                        Idioma::Pt => format!(
                                            "Não dá para usar `[...]` em `{}`.",
                                            outro.nome(self.idioma)
                                        ),
                                        Idioma::En => format!(
                                            "Cannot index `{}` with `[...]`.",
                                            outro.nome(self.idioma)
                                        ),
                                        Idioma::Es => format!(
                                            "No se puede indexar `{}` con `[...]`.",
                                            outro.nome(self.idioma)
                                        ),
                                    },
                                ));
                                self.verificar_expr(valor, None);
                            }
                        }
                    }
                }
                false
            }
            InstrucaoKind::Retorne(expr_opt) => {
                let Some(esperado) = self.retorno_atual.clone() else {
                    if let Some(e) = expr_opt {
                        self.verificar_expr(e, None);
                    }
                    return false;
                };
                match expr_opt {
                    Some(e) => {
                        let tv = self.verificar_expr(e, Some(&esperado));
                        if !tv.compativel_com(&esperado) {
                            self.diagnosticos.push(
                                Diagnostico::erro(
                                    "PTG-0205",
                                    e.span,
                                    texto_local(
                                        self.idioma,
                                        "Tipo de retorno incompatível",
                                        "Incompatible return type",
                                        "Tipo de retorno incompatible",
                                    ),
                                    texto_local(
                                        self.idioma,
                                        "O valor retornado não combina com o tipo declarado na função.",
                                        "The returned value does not match the function return type.",
                                        "El valor retornado no coincide con el tipo declarado en la función.",
                                    ),
                                )
                                .com_tipos(esperado.nome(self.idioma), tv.nome(self.idioma)),
                            );
                        }
                    }
                    None => {
                        if esperado != Tipo::Vazio && esperado != Tipo::Desconhecido {
                            self.diagnosticos.push(
                                Diagnostico::erro(
                                    "PTG-0205",
                                    inst.span,
                                    texto_local(
                                        self.idioma,
                                        "Faltou retornar um valor",
                                        "Missing return value",
                                        "Falta retornar un valor",
                                    ),
                                    texto_local(
                                        self.idioma,
                                        "Esta função exige um valor após `retorne`.",
                                        "This function requires a value after `return`.",
                                        "Esta función requiere un valor después de `retorna`.",
                                    ),
                                )
                                .com_tipos(
                                    esperado.nome(self.idioma),
                                    Tipo::Vazio.nome(self.idioma),
                                ),
                            );
                        }
                    }
                }
                true
            }
            InstrucaoKind::Pare | InstrucaoKind::Continue => false,
            InstrucaoKind::Se {
                condicao,
                entao,
                senao,
            } => {
                let tc = self.verificar_expr(condicao, Some(&Tipo::Logico));
                if tc != Tipo::Logico && tc != Tipo::Desconhecido {
                    self.erro_condicao(condicao.span, &tc);
                }
                self.entrar_escopo();
                let r_entao = self.verificar_bloco_ret(entao);
                self.sair_escopo();
                let r_senao = match senao {
                    Some(Senao::Bloco(b)) => {
                        self.entrar_escopo();
                        let r = self.verificar_bloco_ret(b);
                        self.sair_escopo();
                        r
                    }
                    Some(Senao::Se(s)) => self.verificar_instrucao(s),
                    None => false,
                };
                r_entao && r_senao
            }
            InstrucaoKind::Enquanto { condicao, corpo } => {
                let tc = self.verificar_expr(condicao, Some(&Tipo::Logico));
                if tc != Tipo::Logico && tc != Tipo::Desconhecido {
                    self.erro_condicao(condicao.span, &tc);
                }
                self.entrar_escopo();
                let _ = self.verificar_bloco_ret(corpo);
                self.sair_escopo();
                false
            }
            InstrucaoKind::Para {
                variavel,
                var_span,
                iteravel,
                corpo,
            } => {
                let ti = self.verificar_expr(iteravel, None);
                let tipo_item = match ti {
                    Tipo::Intervalo => Tipo::Inteiro,
                    Tipo::Lista(elem) => *elem,
                    Tipo::Desconhecido => Tipo::Desconhecido,
                    outro => {
                        self.diagnosticos.push(
                            Diagnostico::erro(
                                "PTG-0206",
                                iteravel.span,
                                texto_local(
                                    self.idioma,
                                    "Valor não pode ser percorrido com `para`",
                                    "Value cannot be iterated with `for`",
                                    "El valor no se puede recorrer con `para`",
                                ),
                                texto_local(
                                    self.idioma,
                                    "Use um intervalo como `1..=5` ou uma `Lista`.",
                                    "Use a range like `1..=5` or a `List`.",
                                    "Usa un rango como `1..=5` o una `Lista`.",
                                ),
                            )
                            .com_tipos(
                                texto_local(
                                    self.idioma,
                                    "Intervalo ou Lista",
                                    "Range or List",
                                    "Rango o Lista",
                                ),
                                outro.nome(self.idioma),
                            ),
                        );
                        Tipo::Desconhecido
                    }
                };
                self.entrar_escopo();
                self.declarar_var(variavel.clone(), *var_span, tipo_item, false);
                let _ = self.verificar_bloco_ret(corpo);
                self.sair_escopo();
                false
            }
            InstrucaoKind::Expressao(expr) => {
                self.verificar_expr(expr, None);
                false
            }
        }
    }

    fn verificar_expr(&mut self, expr: &Expr, esperado: Option<&Tipo>) -> Tipo {
        let tipo = match &expr.kind {
            ExprKind::Inteiro(_) => Tipo::Inteiro,
            ExprKind::Real(_) => Tipo::Real,
            ExprKind::Texto(_) => Tipo::Texto,
            ExprKind::Logico(_) => Tipo::Logico,
            ExprKind::TextoInterpolado(partes) => {
                for parte in partes {
                    if let ParteTexto::Ident { nome, span } = parte {
                        match self.buscar_var(nome) {
                            Some(sym) => {
                                if sym.tipo == Tipo::Vazio {
                                    self.diagnosticos.push(Diagnostico::erro(
                                        "PTG-0201",
                                        *span,
                                        texto_local(
                                            self.idioma,
                                            "Valor vazio dentro do texto",
                                            "Void value inside text",
                                            "Valor vacío dentro del texto",
                                        ),
                                        texto_local(
                                            self.idioma,
                                            "Não é possível exibir um valor `Vazio` em `{...}`.",
                                            "Cannot interpolate a `Void` value inside `{...}`.",
                                            "No se puede interpolar un valor `Vacío` dentro de `{...}`.",
                                        ),
                                    ));
                                }
                            }
                            None => self.erro_nao_declarado(nome, *span),
                        }
                    }
                }
                Tipo::Texto
            }
            ExprKind::Ident(nome) => match self.buscar_var(nome) {
                Some(sym) => sym.tipo.clone(),
                None => {
                    self.erro_nao_declarado(nome, expr.span);
                    Tipo::Desconhecido
                }
            },
            ExprKind::Lista(itens) => {
                if itens.is_empty() {
                    if let Some(Tipo::Lista(inner)) = esperado {
                        Tipo::Lista(inner.clone())
                    } else {
                        self.diagnosticos.push(
                            Diagnostico::erro(
                                "PTG-0208",
                                expr.span,
                                texto_local(
                                    self.idioma,
                                    "Lista vazia sem tipo",
                                    "Empty list needs a type",
                                    "Lista vacía sin tipo",
                                ),
                                texto_local(
                                    self.idioma,
                                    "Informe o tipo dos itens ao criar uma lista vazia.",
                                    "Specify the element type when creating an empty list.",
                                    "Especifica el tipo de elementos al crear una lista vacía.",
                                ),
                            )
                            .com_sugestao(texto_local(
                                self.idioma,
                                "constante itens: Lista<Inteiro> = []",
                                "constant items: List<Integer> = []",
                                "constante items: Lista<Entero> = []",
                            )),
                        );
                        Tipo::Lista(Box::new(Tipo::Desconhecido))
                    }
                } else {
                    let elem_hint = match esperado {
                        Some(Tipo::Lista(inner)) => Some(inner.as_ref()),
                        _ => None,
                    };
                    let mut atual = self.verificar_expr(&itens[0], elem_hint);
                    for item in &itens[1..] {
                        let t = self.verificar_expr(item, elem_hint);
                        if t == atual || t == Tipo::Desconhecido {
                            continue;
                        }
                        if atual == Tipo::Desconhecido {
                            atual = t;
                        } else if matches!(
                            (&atual, &t),
                            (Tipo::Inteiro, Tipo::Real) | (Tipo::Real, Tipo::Inteiro)
                        ) {
                            atual = Tipo::Real;
                        } else {
                            self.diagnosticos.push(
                                Diagnostico::erro(
                                    "PTG-0209",
                                    item.span,
                                    texto_local(
                                        self.idioma,
                                        "Tipos misturados na lista",
                                        "Mixed types in list",
                                        "Tipos mezclados en la lista",
                                    ),
                                    texto_local(
                                        self.idioma,
                                        "Todos os itens de uma lista precisam ter o mesmo tipo.",
                                        "All items in a list must have the same type.",
                                        "Todos los elementos de una lista deben tener el mismo tipo.",
                                    ),
                                )
                                .com_tipos(atual.nome(self.idioma), t.nome(self.idioma)),
                            );
                        }
                    }
                    Tipo::Lista(Box::new(atual))
                }
            }
            ExprKind::Unario { op, expr: inner } => {
                let ti = self.verificar_expr(inner, None);
                match op {
                    OpUnario::Neg => {
                        if ti.eh_numerico() || ti == Tipo::Desconhecido {
                            ti
                        } else {
                            self.erro_operador(expr.span, "-", &ti, None);
                            Tipo::Desconhecido
                        }
                    }
                    OpUnario::Nao => {
                        if ti == Tipo::Logico || ti == Tipo::Desconhecido {
                            Tipo::Logico
                        } else {
                            self.erro_operador(expr.span, "não", &ti, None);
                            Tipo::Desconhecido
                        }
                    }
                }
            }
            ExprKind::Binario { op, esq, dir } => {
                let te = self.verificar_expr(esq, None);
                let td = self.verificar_expr(dir, None);
                if te == Tipo::Desconhecido || td == Tipo::Desconhecido {
                    return match op {
                        OpBinario::Igual
                        | OpBinario::Diferente
                        | OpBinario::Menor
                        | OpBinario::MenorIgual
                        | OpBinario::Maior
                        | OpBinario::MaiorIgual
                        | OpBinario::E
                        | OpBinario::Ou => Tipo::Logico,
                        OpBinario::Div => Tipo::Real,
                        _ => Tipo::Desconhecido,
                    };
                }
                match op {
                    OpBinario::Soma => {
                        if te == Tipo::Texto && td == Tipo::Texto {
                            Tipo::Texto
                        } else if te == Tipo::Inteiro && td == Tipo::Inteiro {
                            Tipo::Inteiro
                        } else if te.eh_numerico() && td.eh_numerico() {
                            Tipo::Real
                        } else {
                            self.erro_operador(expr.span, "+", &te, Some(&td));
                            Tipo::Desconhecido
                        }
                    }
                    OpBinario::Sub | OpBinario::Mult | OpBinario::Mod => {
                        if te == Tipo::Inteiro && td == Tipo::Inteiro {
                            Tipo::Inteiro
                        } else if te.eh_numerico() && td.eh_numerico() {
                            Tipo::Real
                        } else {
                            let sym = match op {
                                OpBinario::Sub => "-",
                                OpBinario::Mult => "*",
                                _ => "%",
                            };
                            self.erro_operador(expr.span, sym, &te, Some(&td));
                            Tipo::Desconhecido
                        }
                    }
                    OpBinario::Div => {
                        if te.eh_numerico() && td.eh_numerico() {
                            // Division always yields Real / Divisão sempre retorna Real.
                            Tipo::Real
                        } else {
                            self.erro_operador(expr.span, "/", &te, Some(&td));
                            Tipo::Desconhecido
                        }
                    }
                    OpBinario::Menor
                    | OpBinario::MenorIgual
                    | OpBinario::Maior
                    | OpBinario::MaiorIgual => {
                        if te.eh_numerico() && td.eh_numerico() {
                            Tipo::Logico
                        } else {
                            self.erro_operador(expr.span, "< / >", &te, Some(&td));
                            Tipo::Logico
                        }
                    }
                    OpBinario::Igual | OpBinario::Diferente => {
                        if te.compativel_com(&td) || td.compativel_com(&te) {
                            Tipo::Logico
                        } else {
                            self.erro_operador(expr.span, "== / !=", &te, Some(&td));
                            Tipo::Logico
                        }
                    }
                    OpBinario::E | OpBinario::Ou => {
                        if te == Tipo::Logico && td == Tipo::Logico {
                            Tipo::Logico
                        } else {
                            self.erro_operador(
                                expr.span,
                                if *op == OpBinario::E { "e" } else { "ou" },
                                &te,
                                Some(&td),
                            );
                            Tipo::Logico
                        }
                    }
                }
            }
            ExprKind::Intervalo { inicio, fim, .. } => {
                let ti = self.verificar_expr(inicio, Some(&Tipo::Inteiro));
                let tf = self.verificar_expr(fim, Some(&Tipo::Inteiro));
                if (ti != Tipo::Inteiro && ti != Tipo::Desconhecido)
                    || (tf != Tipo::Inteiro && tf != Tipo::Desconhecido)
                {
                    self.diagnosticos.push(Diagnostico::erro(
                        "PTG-0210",
                        expr.span,
                        texto_local(
                            self.idioma,
                            "Intervalo exige números inteiros",
                            "Range requires integer bounds",
                            "El rango requiere números enteros",
                        ),
                        texto_local(
                            self.idioma,
                            "Use dois valores `Inteiro`, como `1..=5`.",
                            "Use two `Integer` values, such as `1..=5`.",
                            "Usa dos valores `Entero`, como `1..=5`.",
                        ),
                    ));
                }
                Tipo::Intervalo
            }
            ExprKind::Chamada { alvo, args } => {
                self.verificar_chamada(expr.id, alvo, args, expr.span)
            }
            ExprKind::Indice { alvo, indice } => {
                let ta = self.verificar_expr(alvo, None);
                let ti = self.verificar_expr(indice, Some(&Tipo::Inteiro));
                if ti != Tipo::Inteiro && ti != Tipo::Desconhecido {
                    self.diagnosticos.push(Diagnostico::erro(
                        "PTG-0207",
                        indice.span,
                        texto_local(
                            self.idioma,
                            "Índice precisa ser `Inteiro`",
                            "Index must be `Integer`",
                            "El índice debe ser `Entero`",
                        ),
                        match self.idioma {
                            Idioma::Pt => format!("Recebido: {}.", ti.nome(self.idioma)),
                            Idioma::En => format!("Received: {}.", ti.nome(self.idioma)),
                            Idioma::Es => format!("Recibido: {}.", ti.nome(self.idioma)),
                        },
                    ));
                }
                match ta {
                    Tipo::Lista(elem) => *elem,
                    Tipo::Desconhecido => Tipo::Desconhecido,
                    outro => {
                        self.diagnosticos.push(Diagnostico::erro(
                            "PTG-0207",
                            alvo.span,
                            texto_local(
                                self.idioma,
                                "Valor não é uma lista",
                                "Value is not a list",
                                "El valor no es una lista",
                            ),
                            match self.idioma {
                                Idioma::Pt => format!(
                                    "Não é possível acessar `[...]` em `{}`.",
                                    outro.nome(self.idioma)
                                ),
                                Idioma::En => format!(
                                    "Cannot index `{}` with `[...]`.",
                                    outro.nome(self.idioma)
                                ),
                                Idioma::Es => format!(
                                    "No se puede indexar `{}` con `[...]`.",
                                    outro.nome(self.idioma)
                                ),
                            },
                        ));
                        Tipo::Desconhecido
                    }
                }
            }
        };

        self.tipos_expr.insert(expr.id, tipo.clone());
        tipo
    }

    fn verificar_chamada(&mut self, call_id: u32, alvo: &Expr, args: &[Expr], span: Faixa) -> Tipo {
        let ExprKind::Ident(nome) = &alvo.kind else {
            self.diagnosticos.push(Diagnostico::erro(
                "PTG-0211",
                alvo.span,
                texto_local(
                    self.idioma,
                    "Expressão não é uma função",
                    "Expression is not callable",
                    "La expresión no es una función",
                ),
                texto_local(
                    self.idioma,
                    "No MVP, chame uma função pelo nome.",
                    "In the MVP, call functions by name.",
                    "En el MVP, llama a las funciones por su nombre.",
                ),
            ));
            for a in args {
                self.verificar_expr(a, None);
            }
            return Tipo::Desconhecido;
        };

        // User functions shadow built-ins if declared with the same name.
        if let Some(sig) = self.funcoes.get(nome).cloned() {
            self.chamadas.insert(call_id, InfoChamada::Usuario);
            if args.len() != sig.params.len() {
                self.erro_qtd_args(span, nome, sig.params.len(), args.len());
            }
            for (i, arg) in args.iter().enumerate() {
                let esp = sig.params.get(i);
                let ta = self.verificar_expr(arg, esp);
                if let Some(esperado) = esp {
                    if !ta.compativel_com(esperado) {
                        self.erro_tipo(arg.span, esperado, &ta, nome);
                    }
                }
            }
            return sig.retorno;
        }

        if let Some(nativa) = FuncaoNativa::buscar(self.idioma, nome) {
            self.chamadas.insert(call_id, InfoChamada::Nativa(nativa));
            return match nativa {
                FuncaoNativa::Escreva => {
                    if args.len() != 1 {
                        self.erro_qtd_args(span, nome, 1, args.len());
                    }
                    for a in args {
                        let t = self.verificar_expr(a, None);
                        if t == Tipo::Vazio {
                            self.diagnosticos.push(Diagnostico::erro(
                                "PTG-0201",
                                a.span,
                                texto_local(
                                    self.idioma,
                                    "Não é possível imprimir `Vazio`",
                                    "Cannot print `Void`",
                                    "No se puede imprimir `Vacío`",
                                ),
                                texto_local(
                                    self.idioma,
                                    "Passe um valor como número, texto, lógico ou lista.",
                                    "Pass a number, text, boolean or list value.",
                                    "Pasa un número, texto, lógico o lista.",
                                ),
                            ));
                        }
                    }
                    Tipo::Vazio
                }
                FuncaoNativa::Tamanho => {
                    if args.len() != 1 {
                        self.erro_qtd_args(span, nome, 1, args.len());
                    }
                    if let Some(a) = args.first() {
                        let t = self.verificar_expr(a, None);
                        if !matches!(t, Tipo::Texto | Tipo::Lista(_) | Tipo::Desconhecido) {
                            self.diagnosticos.push(
                                Diagnostico::erro(
                                    "PTG-0201",
                                    a.span,
                                    texto_local(
                                        self.idioma,
                                        "Tipo incompatível para `tamanho`",
                                        "Incompatible type for `length`",
                                        "Tipo incompatible para `longitud`",
                                    ),
                                    texto_local(
                                        self.idioma,
                                        "`tamanho` aceita apenas `Texto` ou `Lista`.",
                                        "`length` only accepts `Text` or `List`.",
                                        "`longitud` solo acepta `Texto` o `Lista`.",
                                    ),
                                )
                                .com_tipos("Texto | Lista<T>", t.nome(self.idioma)),
                            );
                        }
                    }
                    Tipo::Inteiro
                }
                FuncaoNativa::Adicione => {
                    if args.len() != 2 {
                        self.erro_qtd_args(span, nome, 2, args.len());
                        for a in args {
                            self.verificar_expr(a, None);
                        }
                        return Tipo::Vazio;
                    }
                    let tl = self.verificar_expr(&args[0], None);
                    match tl {
                        Tipo::Lista(elem) => {
                            let ti = self.verificar_expr(&args[1], Some(&elem));
                            if !ti.compativel_com(&elem) {
                                self.erro_tipo(args[1].span, &elem, &ti, nome);
                            }
                        }
                        Tipo::Desconhecido => {
                            self.verificar_expr(&args[1], None);
                        }
                        outro => {
                            self.diagnosticos.push(
                                Diagnostico::erro(
                                    "PTG-0201",
                                    args[0].span,
                                    texto_local(
                                        self.idioma,
                                        "Primeiro argumento precisa ser `Lista`",
                                        "First argument must be a `List`",
                                        "El primer argumento debe ser una `Lista`",
                                    ),
                                    texto_local(
                                        self.idioma,
                                        "Use `adicione(minha_lista, novo_item)`.",
                                        "Use `add(my_list, new_item)`.",
                                        "Usa `agrega(mi_lista, nuevo_item)`.",
                                    ),
                                )
                                .com_tipos("Lista<T>", outro.nome(self.idioma)),
                            );
                            self.verificar_expr(&args[1], None);
                        }
                    }
                    Tipo::Vazio
                }
            };
        }

        if self.buscar_var(nome).is_some() {
            self.diagnosticos.push(Diagnostico::erro(
                "PTG-0211",
                alvo.span,
                texto_local(
                    self.idioma,
                    "Este nome não é uma função",
                    "This name is not a function",
                    "Este nombre no es una función",
                ),
                match self.idioma {
                    Idioma::Pt => {
                        format!("`{nome}` é uma variável e não pode ser chamada com `()`.")
                    }
                    Idioma::En => format!("`{nome}` is a variable and cannot be called with `()`."),
                    Idioma::Es => {
                        format!("`{nome}` es una variable y no se puede llamar con `()`.")
                    }
                },
            ));
        } else {
            self.erro_nao_declarado(nome, alvo.span);
        }
        for a in args {
            self.verificar_expr(a, None);
        }
        Tipo::Desconhecido
    }

    fn erro_nao_declarado(&mut self, nome: &str, span: Faixa) {
        self.diagnosticos.push(Diagnostico::erro(
            "PTG-0301",
            span,
            texto_local(
                self.idioma,
                "Nome não declarado",
                "Undeclared name",
                "Nombre no declarado",
            ),
            match self.idioma {
                Idioma::Pt => format!("Ainda não declaramos `{nome}` neste escopo."),
                Idioma::En => format!("`{nome}` has not been declared in this scope."),
                Idioma::Es => format!("`{nome}` aún no ha sido declarado en este ámbito."),
            },
        ));
    }

    fn erro_tipo(&mut self, span: Faixa, esperado: &Tipo, recebido: &Tipo, _contexto: &str) {
        let mut diag = Diagnostico::erro(
            "PTG-0201",
            span,
            texto_local(
                self.idioma,
                "Tipos incompatíveis",
                "Incompatible types",
                "Tipos incompatibles",
            ),
            match self.idioma {
                Idioma::Pt => format!(
                    "Esperávamos um valor do tipo {}, mas encontramos {}.",
                    esperado.nome(self.idioma),
                    recebido.nome(self.idioma)
                ),
                Idioma::En => format!(
                    "Expected a value of type {}, but found {}.",
                    esperado.nome(self.idioma),
                    recebido.nome(self.idioma)
                ),
                Idioma::Es => format!(
                    "Esperábamos un valor de tipo {}, pero encontramos {}.",
                    esperado.nome(self.idioma),
                    recebido.nome(self.idioma)
                ),
            },
        )
        .com_tipos(esperado.nome(self.idioma), recebido.nome(self.idioma));

        if esperado == &Tipo::Inteiro && recebido == &Tipo::Texto {
            diag = diag.com_sugestao(texto_local(
                self.idioma,
                "Use um número sem aspas, por exemplo: 23",
                "Use a number without quotes, for example: 23",
                "Usa un número sin comillas, por ejemplo: 23",
            ));
        }
        self.diagnosticos.push(diag);
    }

    fn erro_condicao(&mut self, span: Faixa, recebido: &Tipo) {
        self.diagnosticos.push(
            Diagnostico::erro(
                "PTG-0202",
                span,
                texto_local(
                    self.idioma,
                    "Condição precisa ser `Lógico`",
                    "Condition must be `Boolean`",
                    "La condición debe ser `Lógico`",
                ),
                texto_local(
                    self.idioma,
                    "Use uma comparação (ex.: `idade >= 18`) ou `verdadeiro`/`falso`.",
                    "Use a comparison (e.g. `age >= 18`) or `true`/`false`.",
                    "Usa una comparación (ej.: `edad >= 18`) o `verdadero`/`falso`.",
                ),
            )
            .com_tipos(Tipo::Logico.nome(self.idioma), recebido.nome(self.idioma)),
        );
    }

    fn erro_operador(&mut self, span: Faixa, op: &str, te: &Tipo, td: Option<&Tipo>) {
        let msg = match td {
            Some(dir) => match self.idioma {
                Idioma::Pt => format!(
                    "Não dá para aplicar `{op}` entre {} e {}.",
                    te.nome(self.idioma),
                    dir.nome(self.idioma)
                ),
                Idioma::En => format!(
                    "Cannot apply `{op}` between {} and {}.",
                    te.nome(self.idioma),
                    dir.nome(self.idioma)
                ),
                Idioma::Es => format!(
                    "No se puede aplicar `{op}` entre {} y {}.",
                    te.nome(self.idioma),
                    dir.nome(self.idioma)
                ),
            },
            None => match self.idioma {
                Idioma::Pt => format!("Não dá para aplicar `{op}` em {}.", te.nome(self.idioma)),
                Idioma::En => format!("Cannot apply `{op}` to {}.", te.nome(self.idioma)),
                Idioma::Es => format!("No se puede aplicar `{op}` a {}.", te.nome(self.idioma)),
            },
        };
        self.diagnosticos.push(Diagnostico::erro(
            "PTG-0203",
            span,
            texto_local(
                self.idioma,
                "Operação incompatível com os tipos",
                "Operator incompatible with types",
                "Operador incompatible con los tipos",
            ),
            msg,
        ));
    }

    fn erro_qtd_args(&mut self, span: Faixa, nome: &str, esp: usize, rec: usize) {
        self.diagnosticos.push(
            Diagnostico::erro(
                "PTG-0204",
                span,
                texto_local(
                    self.idioma,
                    "Quantidade incorreta de argumentos",
                    "Wrong number of arguments",
                    "Cantidad incorrecta de argumentos",
                ),
                match self.idioma {
                    Idioma::Pt => {
                        format!("`{nome}` espera {esp} argumento(s), mas recebeu {rec}.")
                    }
                    Idioma::En => {
                        format!("`{nome}` expects {esp} argument(s), but got {rec}.")
                    }
                    Idioma::Es => {
                        format!("`{nome}` espera {esp} argumento(s), pero recibió {rec}.")
                    }
                },
            )
            .com_tipos(esp.to_string(), rec.to_string()),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexico::lexar;
    use crate::sintaxe::analisar;

    fn checar(src: &str) -> ResultadoSemantica {
        let lex = lexar(src);
        let sin = analisar(&lex, src);
        assert!(
            sin.diagnosticos.is_empty(),
            "parse errors: {:?}",
            sin.diagnosticos
        );
        verificar(&sin.programa)
    }

    #[test]
    fn rejects_integer_assigned_text_with_ptg_0201() {
        let r = checar("constante idade: Inteiro = \"23\"");
        assert_eq!(r.diagnosticos.len(), 1);
        assert_eq!(r.diagnosticos[0].codigo, "PTG-0201");
    }

    #[test]
    fn rejects_reassigning_constant_and_undeclared_name() {
        let r = checar("constante x = 1\nx = 2\ny = 3\n");
        let codigos: Vec<&str> = r.diagnosticos.iter().map(|d| d.codigo).collect();
        assert!(codigos.contains(&"PTG-0302"));
        assert!(codigos.contains(&"PTG-0301"));
    }

    #[test]
    fn division_always_infers_real() {
        let r = checar("constante d: Real = 7 / 2");
        assert!(r.diagnosticos.is_empty(), "{:?}", r.diagnosticos);
        let r_err = checar("constante d: Inteiro = 7 / 2");
        assert_eq!(r_err.diagnosticos[0].codigo, "PTG-0201");
    }

    #[test]
    fn empty_list_requires_annotation() {
        let r = checar("constante a = []");
        assert_eq!(r.diagnosticos[0].codigo, "PTG-0208");
        let ok = checar("constante a: Lista<Inteiro> = []\nadicione(a, 1)\n");
        assert!(ok.diagnosticos.is_empty(), "{:?}", ok.diagnosticos);
    }

    #[test]
    fn missing_return_path_reports_ptg_0205() {
        let r = checar("função f(x: Inteiro) -> Inteiro {\n  se x > 0 {\n    retorne 1\n  }\n}\n");
        assert_eq!(r.diagnosticos[0].codigo, "PTG-0205");
    }
}
