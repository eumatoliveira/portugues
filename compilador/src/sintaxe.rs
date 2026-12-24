//! Recursive-descent + Pratt parser producing the canonical language-independent AST.
//! Analisador sintático (descida recursiva + Pratt) que gera a AST canônica.

use crate::ast::{
    AlvoAtrib, Bloco, Expr, ExprKind, Funcao, Instrucao, InstrucaoKind, Item, OpBinario, OpUnario,
    Parametro, ParteTexto, Programa, Senao, TipoAnotado,
};
use crate::diagnostico::{texto_local, Diagnostico, Faixa, Posicao};
use crate::idioma::{Idioma, PalavraChave};
use crate::lexico::{ParteTextoLex, ResultadoLexico, Token, TokenKind};

/// Hard nesting limit to prevent stack overflow on malformed/fuzzed input.
const PROFUNDIDADE_MAX: usize = 128;

/// Output of parsing.
#[derive(Debug, Clone)]
pub struct ResultadoSintaxe {
    /// Parsed canonical AST (may be partial when errors were recovered).
    pub programa: Programa,
    /// Syntax diagnostics collected during parsing.
    pub diagnosticos: Vec<Diagnostico>,
}

/// Parses a token stream produced by `lexar`.
/// Analisa o fluxo de tokens produzido por `lexar`.
pub fn analisar(lex: &ResultadoLexico, fonte: &str) -> ResultadoSintaxe {
    let mut parser = Parser {
        idioma: lex.idioma,
        tokens: &lex.tokens,
        linhas: fonte.lines().collect(),
        pos: 0,
        proximo_id: 1,
        em_funcao: false,
        profundidade_laco: 0,
        profundidade_rec: 0,
        diagnosticos: Vec::new(),
    };
    let itens = parser.parse_programa();
    ResultadoSintaxe {
        programa: Programa {
            idioma: lex.idioma,
            itens,
        },
        diagnosticos: parser.diagnosticos,
    }
}

struct Parser<'a> {
    idioma: Idioma,
    tokens: &'a [Token],
    linhas: Vec<&'a str>,
    pos: usize,
    proximo_id: u32,
    em_funcao: bool,
    profundidade_laco: usize,
    profundidade_rec: usize,
    diagnosticos: Vec<Diagnostico>,
}

impl<'a> Parser<'a> {
    fn atual(&self) -> &'a Token {
        self.tokens
            .get(self.pos)
            .unwrap_or_else(|| &self.tokens[self.tokens.len() - 1])
    }

    fn peek_kind(&self) -> &'a TokenKind {
        &self.atual().kind
    }

    fn fim(&self) -> bool {
        self.peek_kind() == &TokenKind::FimArquivo
    }

    fn avancar(&mut self) -> &'a Token {
        let tok = self.atual();
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
        tok
    }

    fn novo_id(&mut self) -> u32 {
        let id = self.proximo_id;
        self.proximo_id = self.proximo_id.saturating_add(1);
        id
    }

    fn texto_da_linha(&self, linha_1based: usize) -> String {
        self.linhas
            .get(linha_1based.saturating_sub(1))
            .map(|s| s.trim().to_owned())
            .unwrap_or_default()
    }

    fn eh_palavra(&self, kw: PalavraChave) -> bool {
        matches!(self.peek_kind(), TokenKind::Palavra(p) if *p == kw)
    }

    fn pular_separadores(&mut self) {
        while matches!(
            self.peek_kind(),
            TokenKind::NovaLinha | TokenKind::PontoVirgula
        ) {
            self.avancar();
        }
    }

    fn pular_quebras(&mut self) {
        while *self.peek_kind() == TokenKind::NovaLinha {
            self.avancar();
        }
    }

    fn esperar_simples(
        &mut self,
        esperado: &TokenKind,
        codigo: &'static str,
        rotulo: &str,
    ) -> bool {
        if self.peek_kind() == esperado {
            self.avancar();
            true
        } else {
            let span = self.atual().span;
            self.diagnosticos.push(Diagnostico::erro(
                codigo,
                span,
                texto_local(
                    self.idioma,
                    "Símbolo esperado não encontrado",
                    "Expected symbol not found",
                    "No se encontró el símbolo esperado",
                ),
                match self.idioma {
                    Idioma::Pt => format!("Esperávamos `{rotulo}` aqui."),
                    Idioma::En => format!("Expected `{rotulo}` here."),
                    Idioma::Es => format!("Se esperaba `{rotulo}` aquí."),
                },
            ));
            false
        }
    }

    fn esperar_ident(&mut self, contexto: &str) -> Option<(String, Faixa)> {
        if let TokenKind::Ident(nome) = self.peek_kind() {
            let span = self.atual().span;
            let nome = nome.clone();
            self.avancar();
            Some((nome, span))
        } else {
            let span = self.atual().span;
            self.diagnosticos.push(Diagnostico::erro(
                "PTG-0103",
                span,
                texto_local(
                    self.idioma,
                    "Nome esperado",
                    "Expected name",
                    "Se esperaba un nombre",
                ),
                match self.idioma {
                    Idioma::Pt => format!("Faltou informar um nome para {contexto}."),
                    Idioma::En => format!("Missing a name for {contexto}."),
                    Idioma::Es => format!("Falta un nombre para {contexto}."),
                },
            ));
            None
        }
    }

    fn sincronizar(&mut self) {
        while !self.fim() {
            match self.peek_kind() {
                TokenKind::NovaLinha | TokenKind::PontoVirgula => {
                    self.avancar();
                    return;
                }
                TokenKind::FechaChave => return,
                TokenKind::Palavra(
                    PalavraChave::Func
                    | PalavraChave::Var
                    | PalavraChave::Const
                    | PalavraChave::If
                    | PalavraChave::While
                    | PalavraChave::For
                    | PalavraChave::Return,
                ) => return,
                _ => {
                    self.avancar();
                }
            }
        }
    }

    fn entrar_recursao(&mut self) -> bool {
        if self.profundidade_rec >= PROFUNDIDADE_MAX {
            self.diagnosticos.push(Diagnostico::erro(
                "PTG-0101",
                self.atual().span,
                texto_local(
                    self.idioma,
                    "Aninhamento profundo demais",
                    "Nesting too deep",
                    "Anidamiento demasiado profundo",
                ),
                texto_local(
                    self.idioma,
                    "Reduza a quantidade de blocos ou parênteses aninhados.",
                    "Reduce the number of nested blocks or parentheses.",
                    "Reduce la cantidad de bloques o paréntesis anidados.",
                ),
            ));
            return false;
        }
        self.profundidade_rec += 1;
        true
    }

    fn sair_recursao(&mut self) {
        self.profundidade_rec = self.profundidade_rec.saturating_sub(1);
    }

    fn parse_programa(&mut self) -> Vec<Item> {
        let mut itens = Vec::new();
        self.pular_separadores();
        while !self.fim() {
            let pos_antes = self.pos;
            if self.eh_palavra(PalavraChave::Func) {
                if let Some(f) = self.parse_funcao() {
                    itens.push(Item::Funcao(f));
                } else {
                    self.sincronizar();
                }
            } else if let Some(inst) = self.parse_instrucao() {
                itens.push(Item::Instrucao(inst));
                self.exigir_fim_instrucao();
            } else {
                self.sincronizar();
            }
            // Guarantee forward progress on any malformed token (e.g. stray `}`).
            if self.pos == pos_antes && !self.fim() {
                self.avancar();
            }
            self.pular_separadores();
        }
        itens
    }

    fn exigir_fim_instrucao(&mut self) {
        if matches!(
            self.peek_kind(),
            TokenKind::NovaLinha
                | TokenKind::PontoVirgula
                | TokenKind::FechaChave
                | TokenKind::FimArquivo
        ) {
            return;
        }
        let span = self.atual().span;
        self.diagnosticos.push(Diagnostico::erro(
            "PTG-0101",
            span,
            texto_local(
                self.idioma,
                "Instrução inesperada na mesma linha",
                "Unexpected token on the same line",
                "Instrucción inesperada en la misma línea",
            ),
            texto_local(
                self.idioma,
                "Coloque cada instrução em uma linha separada (ou use `;`).",
                "Put each statement on its own line (or use `;`).",
                "Coloca cada instrucción en una línea separada (o usa `;`).",
            ),
        ));
        self.sincronizar();
    }

    fn parse_funcao(&mut self) -> Option<Funcao> {
        if !self.entrar_recursao() {
            return None;
        }
        let ini_tok = self.avancar(); // `função` / `function` / `función`
        let ini = ini_tok.span.inicio;

        let (nome, nome_span) = match self.esperar_ident(texto_local(
            self.idioma,
            "a função",
            "the function",
            "la función",
        )) {
            Some(v) => v,
            None => {
                self.sair_recursao();
                return None;
            }
        };

        if !self.esperar_simples(&TokenKind::AbreParen, "PTG-0101", "(") {
            self.sair_recursao();
            return None;
        }

        let mut params = Vec::new();
        while !self.fim() && *self.peek_kind() != TokenKind::FechaParen {
            let Some((p_nome, p_span)) = self.esperar_ident(texto_local(
                self.idioma,
                "o parâmetro",
                "the parameter",
                "el parámetro",
            )) else {
                break;
            };
            if !self.esperar_simples(&TokenKind::DoisPontos, "PTG-0104", ":") {
                break;
            }
            let Some(p_tipo) = self.parse_tipo() else {
                break;
            };
            let fim = p_tipo.span.fim;
            params.push(Parametro {
                nome: p_nome,
                nome_span: p_span,
                tipo: p_tipo,
                span: Faixa::nova(p_span.inicio, fim),
            });
            if *self.peek_kind() == TokenKind::Virgula {
                self.avancar();
            } else {
                break;
            }
        }
        self.esperar_simples(&TokenKind::FechaParen, "PTG-0102", ")");

        let retorno = if *self.peek_kind() == TokenKind::Seta {
            self.avancar();
            self.parse_tipo()
        } else {
            None
        };

        let em_funcao_ant = self.em_funcao;
        let lacos_ant = self.profundidade_laco;
        self.em_funcao = true;
        self.profundidade_laco = 0;

        self.pular_quebras();
        let corpo = self.parse_bloco();

        self.em_funcao = em_funcao_ant;
        self.profundidade_laco = lacos_ant;
        self.sair_recursao();
        let corpo = corpo?;

        let eh_principal = nome == self.idioma.nome_principal();
        let fim = corpo.span.fim;
        Some(Funcao {
            nome,
            nome_span,
            eh_principal,
            params,
            retorno,
            corpo,
            span: Faixa::nova(ini, fim),
        })
    }

    fn parse_tipo(&mut self) -> Option<TipoAnotado> {
        let (nome, span) = match self.peek_kind() {
            TokenKind::Ident(s) => {
                let sp = self.atual().span;
                let s = s.clone();
                self.avancar();
                (s, sp)
            }
            _ => {
                let sp = self.atual().span;
                self.diagnosticos.push(Diagnostico::erro(
                    "PTG-0104",
                    sp,
                    texto_local(
                        self.idioma,
                        "Tipo esperado",
                        "Expected type",
                        "Se esperaba un tipo",
                    ),
                    texto_local(
                        self.idioma,
                        "Informe um tipo como Inteiro, Real, Texto, Lógico, Lista<T> ou Vazio.",
                        "Provide a type like Integer, Real, Text, Boolean, List<T> or Void.",
                        "Indica un tipo como Entero, Real, Texto, Lógico, Lista<T> o Vacío.",
                    ),
                ));
                return None;
            }
        };

        let mut fim = span.fim;
        let arg = if *self.peek_kind() == TokenKind::Menor {
            self.avancar();
            let inner = self.parse_tipo()?;
            let fechou = self.atual().span.fim;
            if self.esperar_simples(&TokenKind::Maior, "PTG-0102", ">") {
                fim = self.tokens[self.pos.saturating_sub(1)].span.fim;
            } else {
                fim = fechou;
            }
            Some(Box::new(inner))
        } else {
            None
        };

        Some(TipoAnotado {
            nome,
            arg,
            span: Faixa::nova(span.inicio, fim),
        })
    }

    fn parse_bloco(&mut self) -> Option<Bloco> {
        if !self.entrar_recursao() {
            return None;
        }
        let ini = self.atual().span.inicio;
        if !self.esperar_simples(&TokenKind::AbreChave, "PTG-0101", "{") {
            self.sair_recursao();
            return None;
        }

        let mut instrucoes = Vec::new();
        self.pular_separadores();
        while !self.fim() && *self.peek_kind() != TokenKind::FechaChave {
            let pos_antes = self.pos;
            if self.eh_palavra(PalavraChave::Func) {
                let sp = self.atual().span;
                self.diagnosticos.push(Diagnostico::erro(
                    "PTG-0101",
                    sp,
                    texto_local(
                        self.idioma,
                        "Função dentro de bloco não é permitida",
                        "Nested functions are not allowed",
                        "No se permiten funciones dentro de bloques",
                    ),
                    texto_local(
                        self.idioma,
                        "Declare funções no nível principal do arquivo.",
                        "Declare functions at the top level of the file.",
                        "Declara las funciones en el nivel superior del archivo.",
                    ),
                ));
                self.sincronizar();
            } else if let Some(inst) = self.parse_instrucao() {
                instrucoes.push(inst);
                self.exigir_fim_instrucao();
            } else {
                self.sincronizar();
            }
            // Guarantee forward progress inside blocks as well.
            if self.pos == pos_antes && !self.fim() && *self.peek_kind() != TokenKind::FechaChave {
                self.avancar();
            }
            self.pular_separadores();
        }

        let fechou = self.esperar_simples(&TokenKind::FechaChave, "PTG-0102", "}");
        let fim = if fechou {
            self.tokens[self.pos.saturating_sub(1)].span.fim
        } else {
            self.atual().span.fim
        };
        self.sair_recursao();
        Some(Bloco {
            instrucoes,
            span: Faixa::nova(ini, fim),
        })
    }

    fn parse_instrucao(&mut self) -> Option<Instrucao> {
        let ini = self.atual().span.inicio;
        let linha_origem = ini.linha;
        let texto_origem = self.texto_da_linha(linha_origem);

        let kind = match self.peek_kind() {
            TokenKind::Palavra(PalavraChave::Var) => self.parse_decl_var(true)?,
            TokenKind::Palavra(PalavraChave::Const) => self.parse_decl_var(false)?,
            TokenKind::Palavra(PalavraChave::Return) => self.parse_retorne()?,
            TokenKind::Palavra(PalavraChave::Break) => {
                let sp = self.avancar().span;
                if self.profundidade_laco == 0 {
                    self.diagnosticos.push(Diagnostico::erro(
                        "PTG-0106",
                        sp,
                        texto_local(
                            self.idioma,
                            "`pare` fora de laço",
                            "`break` outside loop",
                            "`rompe` fuera de bucle",
                        ),
                        texto_local(
                            self.idioma,
                            "Use `pare` apenas dentro de `enquanto` ou `para`.",
                            "Use `break` only inside `while` or `for`.",
                            "Usa `rompe` solo dentro de `mientras` o `para`.",
                        ),
                    ));
                }
                InstrucaoKind::Pare
            }
            TokenKind::Palavra(PalavraChave::Continue) => {
                let sp = self.avancar().span;
                if self.profundidade_laco == 0 {
                    self.diagnosticos.push(Diagnostico::erro(
                        "PTG-0106",
                        sp,
                        texto_local(
                            self.idioma,
                            "`continue` fora de laço",
                            "`continue` outside loop",
                            "`continúa` fuera de bucle",
                        ),
                        texto_local(
                            self.idioma,
                            "Use `continue` apenas dentro de `enquanto` ou `para`.",
                            "Use `continue` only inside `while` or `for`.",
                            "Usa `continúa` solo dentro de `mientras` o `para`.",
                        ),
                    ));
                }
                InstrucaoKind::Continue
            }
            TokenKind::Palavra(PalavraChave::If) => self.parse_se()?,
            TokenKind::Palavra(PalavraChave::While) => self.parse_enquanto()?,
            TokenKind::Palavra(PalavraChave::For) => self.parse_para()?,
            _ => {
                let expr = self.parse_expr(0)?;
                if *self.peek_kind() == TokenKind::Igual {
                    let eq_span = self.avancar().span;
                    let valor = self.parse_expr(0)?;
                    let alvo = match expr.kind {
                        ExprKind::Ident(nome) => AlvoAtrib::Ident {
                            nome,
                            span: expr.span,
                        },
                        ExprKind::Indice { alvo, indice } => match alvo.kind {
                            ExprKind::Ident(nome) => AlvoAtrib::Indice {
                                nome,
                                nome_span: alvo.span,
                                indice: *indice,
                            },
                            _ => {
                                self.diagnosticos.push(Diagnostico::erro(
                                    "PTG-0108",
                                    eq_span,
                                    texto_local(
                                        self.idioma,
                                        "Alvo de atribuição inválido",
                                        "Invalid assignment target",
                                        "Destino de asignación inválido",
                                    ),
                                    texto_local(
                                        self.idioma,
                                        "Só é possível atribuir a uma variável ou item de lista (ex.: `lista[0] = 5`).",
                                        "You can only assign to a variable or list element (e.g. `list[0] = 5`).",
                                        "Solo puedes asignar a una variable o elemento de lista (ej.: `lista[0] = 5`).",
                                    ),
                                ));
                                return None;
                            }
                        },
                        _ => {
                            self.diagnosticos.push(Diagnostico::erro(
                                "PTG-0108",
                                expr.span,
                                texto_local(
                                    self.idioma,
                                    "Alvo de atribuição inválido",
                                    "Invalid assignment target",
                                    "Destino de asignación inválido",
                                ),
                                texto_local(
                                    self.idioma,
                                    "Só é possível atribuir a uma variável ou item de lista.",
                                    "You can only assign to a variable or list element.",
                                    "Solo puedes asignar a una variable o elemento de lista.",
                                ),
                            ));
                            return None;
                        }
                    };
                    InstrucaoKind::Atribuicao { alvo, valor }
                } else {
                    InstrucaoKind::Expressao(expr)
                }
            }
        };

        let fim = self.tokens[self.pos.saturating_sub(1)].span.fim;
        Some(Instrucao {
            kind,
            span: Faixa::nova(ini, fim),
            linha_origem,
            texto_origem,
        })
    }

    fn parse_decl_var(&mut self, mutavel: bool) -> Option<InstrucaoKind> {
        self.avancar(); // `variável` / `constante`
        let (nome, nome_span) = self.esperar_ident(texto_local(
            self.idioma,
            if mutavel {
                "a variável"
            } else {
                "a constante"
            },
            if mutavel {
                "the variable"
            } else {
                "the constant"
            },
            if mutavel {
                "la variable"
            } else {
                "la constante"
            },
        ))?;

        let tipo = if *self.peek_kind() == TokenKind::DoisPontos {
            self.avancar();
            Some(self.parse_tipo()?)
        } else {
            None
        };

        if !self.esperar_simples(&TokenKind::Igual, "PTG-0101", "=") {
            return None;
        }
        let valor = self.parse_expr(0)?;
        Some(InstrucaoKind::DeclVar {
            mutavel,
            nome,
            nome_span,
            tipo,
            valor,
        })
    }

    fn parse_retorne(&mut self) -> Option<InstrucaoKind> {
        let sp = self.avancar().span;
        if !self.em_funcao {
            self.diagnosticos.push(Diagnostico::erro(
                "PTG-0107",
                sp,
                texto_local(
                    self.idioma,
                    "`retorne` fora de função",
                    "`return` outside function",
                    "`retorna` fuera de función",
                ),
                texto_local(
                    self.idioma,
                    "Use `retorne` apenas dentro de uma função.",
                    "Use `return` only inside a function.",
                    "Usa `retorna` solo dentro de una función.",
                ),
            ));
        }
        let expr = if matches!(
            self.peek_kind(),
            TokenKind::NovaLinha
                | TokenKind::PontoVirgula
                | TokenKind::FechaChave
                | TokenKind::FimArquivo
        ) {
            None
        } else {
            Some(self.parse_expr(0)?)
        };
        Some(InstrucaoKind::Retorne(expr))
    }

    fn parse_se(&mut self) -> Option<InstrucaoKind> {
        if !self.entrar_recursao() {
            return None;
        }
        self.avancar(); // `se` / `if` / `si`
        let condicao = self.parse_expr(0)?;
        self.pular_quebras();
        let entao = self.parse_bloco()?;

        let senao = if self.eh_palavra(PalavraChave::Else) {
            self.avancar();
            self.pular_quebras();
            if self.eh_palavra(PalavraChave::If) {
                let ini = self.atual().span.inicio;
                let linha_origem = ini.linha;
                let texto_origem = self.texto_da_linha(linha_origem);
                let kind = self.parse_se()?;
                let fim = self.tokens[self.pos.saturating_sub(1)].span.fim;
                Some(Senao::Se(Box::new(Instrucao {
                    kind,
                    span: Faixa::nova(ini, fim),
                    linha_origem,
                    texto_origem,
                })))
            } else {
                Some(Senao::Bloco(self.parse_bloco()?))
            }
        } else {
            None
        };

        self.sair_recursao();
        Some(InstrucaoKind::Se {
            condicao,
            entao,
            senao,
        })
    }

    fn parse_enquanto(&mut self) -> Option<InstrucaoKind> {
        self.avancar(); // `enquanto`
        let condicao = self.parse_expr(0)?;
        self.pular_quebras();
        self.profundidade_laco += 1;
        let corpo = self.parse_bloco();
        self.profundidade_laco = self.profundidade_laco.saturating_sub(1);
        Some(InstrucaoKind::Enquanto {
            condicao,
            corpo: corpo?,
        })
    }

    fn parse_para(&mut self) -> Option<InstrucaoKind> {
        self.avancar(); // `para`
        let (variavel, var_span) = self.esperar_ident(texto_local(
            self.idioma,
            "a variável do laço",
            "the loop variable",
            "la variable del bucle",
        ))?;
        if !self.eh_palavra(PalavraChave::In) {
            let sp = self.atual().span;
            self.diagnosticos.push(Diagnostico::erro(
                "PTG-0101",
                sp,
                texto_local(
                    self.idioma,
                    "Faltou a palavra `em` no laço `para`",
                    "Missing `in` in `for` loop",
                    "Falta `en` en el bucle `para`",
                ),
                texto_local(
                    self.idioma,
                    "Exemplo: para número em 1..=5 { escreva(número) }",
                    "Example: for number in 1..=5 { print(number) }",
                    "Ejemplo: para número en 1..=5 { escribe(número) }",
                ),
            ));
            return None;
        }
        self.avancar(); // `em` / `in` / `en`
        let iteravel = self.parse_expr(0)?;
        self.pular_quebras();
        self.profundidade_laco += 1;
        let corpo = self.parse_bloco();
        self.profundidade_laco = self.profundidade_laco.saturating_sub(1);
        Some(InstrucaoKind::Para {
            variavel,
            var_span,
            iteravel,
            corpo: corpo?,
        })
    }

    /// Pratt expression parser / Analisador de expressões Pratt.
    fn parse_expr(&mut self, min_bp: u8) -> Option<Expr> {
        if !self.entrar_recursao() {
            return None;
        }

        let mut lhs = self.parse_prefixo()?;

        loop {
            // Postfix call `(...)` and index `[...]` (binding power 17).
            match self.peek_kind() {
                TokenKind::AbreParen if 17 >= min_bp => {
                    self.avancar();
                    let mut args = Vec::new();
                    while !self.fim() && *self.peek_kind() != TokenKind::FechaParen {
                        let Some(arg) = self.parse_expr(0) else {
                            break;
                        };
                        args.push(arg);
                        if *self.peek_kind() == TokenKind::Virgula {
                            self.avancar();
                        } else {
                            break;
                        }
                    }
                    let fechou = self.esperar_simples(&TokenKind::FechaParen, "PTG-0102", ")");
                    let fim = if fechou {
                        self.tokens[self.pos.saturating_sub(1)].span.fim
                    } else {
                        self.atual().span.fim
                    };
                    let id = self.novo_id();
                    let ini = lhs.span.inicio;
                    lhs = Expr {
                        id,
                        kind: ExprKind::Chamada {
                            alvo: Box::new(lhs),
                            args,
                        },
                        span: Faixa::nova(ini, fim),
                    };
                    continue;
                }
                TokenKind::AbreColchete if 17 >= min_bp => {
                    self.avancar();
                    let indice = self.parse_expr(0)?;
                    let fechou = self.esperar_simples(&TokenKind::FechaColchete, "PTG-0102", "]");
                    let fim = if fechou {
                        self.tokens[self.pos.saturating_sub(1)].span.fim
                    } else {
                        self.atual().span.fim
                    };
                    let id = self.novo_id();
                    let ini = lhs.span.inicio;
                    lhs = Expr {
                        id,
                        kind: ExprKind::Indice {
                            alvo: Box::new(lhs),
                            indice: Box::new(indice),
                        },
                        span: Faixa::nova(ini, fim),
                    };
                    continue;
                }
                _ => {}
            }

            // Range operators `..` and `..=` (binding power 9..10).
            if matches!(
                self.peek_kind(),
                TokenKind::PontoPonto | TokenKind::PontoPontoIgual
            ) {
                let (l_bp, r_bp) = (9, 10);
                if l_bp < min_bp {
                    break;
                }
                let inclusivo = self.avancar().kind == TokenKind::PontoPontoIgual;
                let rhs = self.parse_expr(r_bp)?;
                let ini = lhs.span.inicio;
                let fim = rhs.span.fim;
                let id = self.novo_id();
                lhs = Expr {
                    id,
                    kind: ExprKind::Intervalo {
                        inicio: Box::new(lhs),
                        fim: Box::new(rhs),
                        inclusivo,
                    },
                    span: Faixa::nova(ini, fim),
                };
                continue;
            }

            let Some((op, l_bp, r_bp)) = infix_bp(self.peek_kind()) else {
                break;
            };
            if l_bp < min_bp {
                break;
            }
            self.avancar();
            let rhs = self.parse_expr(r_bp)?;
            let ini = lhs.span.inicio;
            let fim = rhs.span.fim;
            let id = self.novo_id();
            lhs = Expr {
                id,
                kind: ExprKind::Binario {
                    op,
                    esq: Box::new(lhs),
                    dir: Box::new(rhs),
                },
                span: Faixa::nova(ini, fim),
            };
        }

        self.sair_recursao();
        Some(lhs)
    }

    fn parse_prefixo(&mut self) -> Option<Expr> {
        let tok = self.atual();
        match &tok.kind {
            TokenKind::Inteiro(v) => {
                let sp = tok.span;
                let v = *v;
                self.avancar();
                Some(Expr {
                    id: self.novo_id(),
                    kind: ExprKind::Inteiro(v),
                    span: sp,
                })
            }
            TokenKind::Real(v) => {
                let sp = tok.span;
                let v = *v;
                self.avancar();
                Some(Expr {
                    id: self.novo_id(),
                    kind: ExprKind::Real(v),
                    span: sp,
                })
            }
            TokenKind::Texto(s) => {
                let sp = tok.span;
                let s = s.clone();
                self.avancar();
                Some(Expr {
                    id: self.novo_id(),
                    kind: ExprKind::Texto(s),
                    span: sp,
                })
            }
            TokenKind::TextoInterpolado(partes) => {
                let sp = tok.span;
                let convertidas = partes
                    .iter()
                    .map(|p| match p {
                        ParteTextoLex::Literal(s) => ParteTexto::Literal(s.clone()),
                        ParteTextoLex::Ident { nome, span } => ParteTexto::Ident {
                            nome: nome.clone(),
                            span: *span,
                        },
                    })
                    .collect();
                self.avancar();
                Some(Expr {
                    id: self.novo_id(),
                    kind: ExprKind::TextoInterpolado(convertidas),
                    span: sp,
                })
            }
            TokenKind::Palavra(PalavraChave::True) => {
                let sp = tok.span;
                self.avancar();
                Some(Expr {
                    id: self.novo_id(),
                    kind: ExprKind::Logico(true),
                    span: sp,
                })
            }
            TokenKind::Palavra(PalavraChave::False) => {
                let sp = tok.span;
                self.avancar();
                Some(Expr {
                    id: self.novo_id(),
                    kind: ExprKind::Logico(false),
                    span: sp,
                })
            }
            TokenKind::Ident(nome) => {
                let sp = tok.span;
                let nome = nome.clone();
                self.avancar();
                Some(Expr {
                    id: self.novo_id(),
                    kind: ExprKind::Ident(nome),
                    span: sp,
                })
            }
            TokenKind::Menos => {
                let ini = tok.span.inicio;
                self.avancar();
                let expr = self.parse_expr(15)?;
                let fim = expr.span.fim;
                Some(Expr {
                    id: self.novo_id(),
                    kind: ExprKind::Unario {
                        op: OpUnario::Neg,
                        expr: Box::new(expr),
                    },
                    span: Faixa::nova(ini, fim),
                })
            }
            TokenKind::Palavra(PalavraChave::Not) => {
                let ini = tok.span.inicio;
                self.avancar();
                let expr = self.parse_expr(15)?;
                let fim = expr.span.fim;
                Some(Expr {
                    id: self.novo_id(),
                    kind: ExprKind::Unario {
                        op: OpUnario::Nao,
                        expr: Box::new(expr),
                    },
                    span: Faixa::nova(ini, fim),
                })
            }
            TokenKind::AbreParen => {
                let ini = tok.span.inicio;
                self.avancar();
                let mut expr = self.parse_expr(0)?;
                let fechou = self.esperar_simples(&TokenKind::FechaParen, "PTG-0102", ")");
                let fim = if fechou {
                    self.tokens[self.pos.saturating_sub(1)].span.fim
                } else {
                    self.atual().span.fim
                };
                expr.span = Faixa::nova(ini, fim);
                Some(expr)
            }
            TokenKind::AbreColchete => {
                let ini = tok.span.inicio;
                self.avancar();
                let mut itens = Vec::new();
                while !self.fim() && *self.peek_kind() != TokenKind::FechaColchete {
                    let Some(item) = self.parse_expr(0) else {
                        break;
                    };
                    itens.push(item);
                    if *self.peek_kind() == TokenKind::Virgula {
                        self.avancar();
                    } else {
                        break;
                    }
                }
                let fechou = self.esperar_simples(&TokenKind::FechaColchete, "PTG-0102", "]");
                let fim = if fechou {
                    self.tokens[self.pos.saturating_sub(1)].span.fim
                } else {
                    Posicao::default()
                };
                Some(Expr {
                    id: self.novo_id(),
                    kind: ExprKind::Lista(itens),
                    span: Faixa::nova(ini, fim),
                })
            }
            _ => {
                let sp = tok.span;
                self.diagnosticos.push(Diagnostico::erro(
                    "PTG-0105",
                    sp,
                    texto_local(
                        self.idioma,
                        "Expressão esperada",
                        "Expected expression",
                        "Se esperaba una expresión",
                    ),
                    texto_local(
                        self.idioma,
                        "Esperávamos um número, texto, nome, lista ou parênteses aqui.",
                        "Expected a number, text, name, list or parentheses here.",
                        "Se esperaba un número, texto, nombre, lista o paréntesis aquí.",
                    ),
                ));
                None
            }
        }
    }
}

fn infix_bp(kind: &TokenKind) -> Option<(OpBinario, u8, u8)> {
    Some(match kind {
        TokenKind::Palavra(PalavraChave::Or) => (OpBinario::Ou, 1, 2),
        TokenKind::Palavra(PalavraChave::And) => (OpBinario::E, 3, 4),
        TokenKind::IgualIgual => (OpBinario::Igual, 5, 6),
        TokenKind::Diferente => (OpBinario::Diferente, 5, 6),
        TokenKind::Menor => (OpBinario::Menor, 7, 8),
        TokenKind::MenorIgual => (OpBinario::MenorIgual, 7, 8),
        TokenKind::Maior => (OpBinario::Maior, 7, 8),
        TokenKind::MaiorIgual => (OpBinario::MaiorIgual, 7, 8),
        TokenKind::Mais => (OpBinario::Soma, 11, 12),
        TokenKind::Menos => (OpBinario::Sub, 11, 12),
        TokenKind::Asterisco => (OpBinario::Mult, 13, 14),
        TokenKind::Barra => (OpBinario::Div, 13, 14),
        TokenKind::Porcento => (OpBinario::Mod, 13, 14),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexico::lexar;

    #[test]
    fn pratt_respects_operator_precedence() {
        let src = "constante x = 1 + 2 * 3";
        let lex = lexar(src);
        let sin = analisar(&lex, src);
        assert!(sin.diagnosticos.is_empty(), "{:?}", sin.diagnosticos);
        match &sin.programa.itens[0] {
            Item::Instrucao(inst) => match &inst.kind {
                InstrucaoKind::DeclVar { valor, .. } => match &valor.kind {
                    ExprKind::Binario {
                        op: OpBinario::Soma,
                        esq,
                        dir,
                    } => {
                        assert!(matches!(esq.kind, ExprKind::Inteiro(1)));
                        assert!(matches!(
                            dir.kind,
                            ExprKind::Binario {
                                op: OpBinario::Mult,
                                ..
                            }
                        ));
                    }
                    other => panic!("unexpected expr: {other:?}"),
                },
                other => panic!("unexpected stmt: {other:?}"),
            },
            other => panic!("unexpected item: {other:?}"),
        }
    }

    #[test]
    fn parses_chained_else_if_and_for_range() {
        let src = "se falso {\n  escreva(1)\n} senão se verdadeiro {\n  para i em 1..=3 {\n    escreva(i)\n  }\n} senão {\n  escreva(0)\n}\n";
        let lex = lexar(src);
        let sin = analisar(&lex, src);
        assert!(sin.diagnosticos.is_empty(), "{:?}", sin.diagnosticos);
        assert_eq!(sin.programa.itens.len(), 1);
    }

    #[test]
    fn rejects_break_and_return_outside_contexts() {
        let src = "pare\nretorne 1\n";
        let lex = lexar(src);
        let sin = analisar(&lex, src);
        let codigos: Vec<&str> = sin.diagnosticos.iter().map(|d| d.codigo).collect();
        assert!(codigos.contains(&"PTG-0106"));
        assert!(codigos.contains(&"PTG-0107"));
    }

    #[test]
    fn invalid_assignment_target_reports_ptg_0108() {
        let src = "1 + 2 = 3\n";
        let lex = lexar(src);
        let sin = analisar(&lex, src);
        assert_eq!(sin.diagnosticos[0].codigo, "PTG-0108");
    }
}
