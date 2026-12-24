//! Recursive-descent + Pratt parser that builds the canonical AST from indented code.
//! Analisador sintático: transforma linhas e recuos na AST canônica.

use std::collections::BTreeSet;

use crate::ast::{
    Expr, ExprKind, Funcao, Instrucao, InstrucaoKind, Item, Nome, OpBinario, OpUnario, ParteTexto,
    Programa,
};
use crate::diagnostico::{texto_local, Diagnostico, Faixa};
use crate::idioma::{FuncaoNativa, Idioma, PalavraChave};
use crate::lexico::{ParteTextoLex, ResultadoLexico, Token, TokenKind};

/// Maximum number of blocks or parentheses inside each other.
const NIVEIS_MAX: usize = 48;
/// Maximum height of one expression. Keeps every later recursion safe.
const ALTURA_MAX: usize = 200;

/// Output of parsing.
#[derive(Debug, Clone)]
pub struct ResultadoSintaxe {
    /// Canonical AST. It can be partial when there are errors.
    pub programa: Programa,
    /// Syntax diagnostics.
    pub diagnosticos: Vec<Diagnostico>,
}

/// Parses the tokens produced by `lexar`.
pub fn analisar(lex: &ResultadoLexico, fonte: &str) -> ResultadoSintaxe {
    let mut parser = Parser {
        idioma: lex.idioma,
        tokens: &lex.tokens,
        linhas: fonte.lines().collect(),
        pos: 0,
        proximo_id: 1,
        em_funcao: false,
        lacos: 0,
        niveis: 0,
        em_itens: false,
        em_condicao: false,
        comandos: crate::comandos::achar(&lex.tokens, lex.idioma),
        diagnosticos: Vec::new(),
    };
    let itens = parser.programa();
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
    lacos: usize,
    niveis: usize,
    /// True directly inside `f(...)` or `[...]`, where spaces separate items.
    em_itens: bool,
    /// True in `se` and `enquanto`, where `=` compares.
    em_condicao: bool,
    /// Names called without parentheses, by start byte.
    comandos: BTreeSet<usize>,
    diagnosticos: Vec<Diagnostico>,
}

impl<'a> Parser<'a> {
    fn atual(&self) -> &'a Token {
        &self.tokens[self.pos.min(self.tokens.len() - 1)]
    }

    fn kind(&self) -> &'a TokenKind {
        &self.atual().kind
    }

    fn avancar(&mut self) -> &'a Token {
        let tok = self.atual();
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
        tok
    }

    fn aceitar(&mut self, kind: &TokenKind) -> bool {
        let igual = self.kind() == kind;
        if igual {
            self.avancar();
        }
        igual
    }

    fn eh_palavra(&self, p: PalavraChave) -> bool {
        self.kind() == &TokenKind::Palavra(p)
    }

    /// True when there is no space between the previous token and this one.
    fn colado(&self) -> bool {
        self.pos > 0 && self.tokens[self.pos - 1].span.fim.byte == self.atual().span.inicio.byte
    }

    fn t(&self, pt: &'static str, en: &'static str, es: &'static str) -> &'static str {
        texto_local(self.idioma, pt, en, es)
    }

    fn erro(&mut self, codigo: &'static str, faixa: Faixa, titulo: &str, mensagem: &str) {
        self.diagnosticos
            .push(Diagnostico::erro(codigo, faixa, titulo, mensagem));
    }

    fn fim_de_linha(&self) -> bool {
        matches!(
            self.kind(),
            TokenKind::NovaLinha | TokenKind::FimRecuo | TokenKind::FimArquivo
        )
    }

    /// Drops the rest of a broken line, so one mistake gives one message.
    fn pular_linha(&mut self) {
        while !matches!(self.kind(), TokenKind::NovaLinha | TokenKind::FimArquivo) {
            self.avancar();
        }
        self.aceitar(&TokenKind::NovaLinha);
    }

    fn esperar_fim_de_linha(&mut self) {
        if self.aceitar(&TokenKind::NovaLinha) || self.fim_de_linha() {
            return;
        }
        let faixa = self.atual().span;
        let titulo = self.t(
            "Sobrou algo nesta linha",
            "Unexpected content on this line",
            "Sobra algo en esta línea",
        );
        let msg = self.t(
            "Não entendemos esta parte. Escreva uma instrução em cada linha.",
            "We could not read this part. Write one statement per line.",
            "No entendimos esta parte. Escribe una instrucción en cada línea.",
        );
        self.erro("PTG-0101", faixa, titulo, msg);
        self.pular_linha();
    }

    fn programa(&mut self) -> Vec<Item> {
        let mut itens = Vec::new();
        while self.kind() != &TokenKind::FimArquivo {
            if self.aceitar(&TokenKind::NovaLinha) || self.aceitar(&TokenKind::FimRecuo) {
                continue;
            }
            if self.eh_palavra(PalavraChave::Func) {
                if let Some(f) = self.funcao() {
                    itens.push(Item::Funcao(f));
                }
            } else if self.kind() == &TokenKind::Recuo {
                self.recuo_inesperado();
            } else if let Some(i) = self.instrucao() {
                itens.push(Item::Instrucao(Box::new(i)));
            }
        }
        itens
    }

    fn recuo_inesperado(&mut self) {
        let faixa = self.atual().span;
        let titulo = self.t(
            "Espaço demais no início da linha",
            "Too much space at the start of the line",
            "Demasiado espacio al inicio de la línea",
        );
        let msg = self.t(
            "Esta linha não está dentro de um bloco. Apague os espaços do início.",
            "This line is not inside a block. Remove the leading spaces.",
            "Esta línea no está dentro de un bloque. Borra los espacios del inicio.",
        );
        self.erro("PTG-0110", faixa, titulo, msg);
        // The lines are still read, to find other real mistakes in them.
        self.bloco_apos_quebra();
    }

    fn nome(&mut self) -> Option<Nome> {
        let tok = self.atual();
        if let TokenKind::Ident(texto) = &tok.kind {
            self.avancar();
            return Some(Nome {
                texto: texto.clone(),
                span: tok.span,
            });
        }
        let titulo = self.t("Falta um nome", "Missing name", "Falta un nombre");
        let msg = if let TokenKind::Palavra(p) = &tok.kind {
            let palavra = p.grafia(self.idioma);
            match self.idioma {
                Idioma::Pt => {
                    format!("`{palavra}` é uma palavra da linguagem. Escolha outro nome.")
                }
                Idioma::En => format!("`{palavra}` is a language word. Choose another name."),
                Idioma::Es => {
                    format!("`{palavra}` es una palabra del lenguaje. Elige otro nombre.")
                }
            }
        } else {
            self.t(
                "Escreva um nome aqui, por exemplo: `idade`.",
                "Write a name here, for example: `age`.",
                "Escribe un nombre aquí, por ejemplo: `edad`.",
            )
            .to_owned()
        };
        self.erro("PTG-0103", tok.span, titulo, &msg);
        None
    }

    fn funcao(&mut self) -> Option<Funcao> {
        let palavra = self.avancar();
        let cabecalho = self.cabecalho_funcao();
        if cabecalho.is_none() {
            self.pular_linha();
        }
        let em_funcao = std::mem::replace(&mut self.em_funcao, true);
        let lacos = std::mem::take(&mut self.lacos);
        let corpo = self.bloco(palavra.span);
        self.em_funcao = em_funcao;
        self.lacos = lacos;
        let (nome, params) = cabecalho?;
        let descricao = self
            .linhas
            .get(palavra.span.inicio.linha.wrapping_sub(2))
            .and_then(|l| l.trim().strip_prefix("//"))
            .map(|l| l.trim().to_owned())
            .filter(|l| !l.is_empty());
        Some(Funcao {
            eh_principal: nome.texto == self.idioma.nome_principal(),
            span: Faixa::nova(palavra.span.inicio, nome.span.fim),
            nome,
            params,
            descricao,
            corpo,
        })
    }

    fn cabecalho_funcao(&mut self) -> Option<(Nome, Vec<Nome>)> {
        let nome = self.nome()?;
        let mut params = Vec::new();
        if self.aceitar(&TokenKind::AbreParen) {
            while !matches!(
                self.kind(),
                TokenKind::FechaParen | TokenKind::NovaLinha | TokenKind::FimArquivo
            ) {
                params.push(self.nome()?);
            }
            self.fechar(&TokenKind::FechaParen, ")");
        } else {
            // The parentheses are optional: `função soma a b`.
            while !self.fim_de_linha() {
                params.push(self.nome()?);
            }
        }
        self.esperar_fim_de_linha();
        Some((nome, params))
    }

    fn fechar(&mut self, esperado: &TokenKind, simbolo: &str) -> bool {
        if self.aceitar(esperado) {
            return true;
        }
        let faixa = self.atual().span;
        let titulo = match self.idioma {
            Idioma::Pt => format!("Faltou fechar com `{simbolo}`"),
            Idioma::En => format!("Missing closing `{simbolo}`"),
            Idioma::Es => format!("Falta cerrar con `{simbolo}`"),
        };
        let msg = self.t(
            "Confira se cada símbolo aberto também foi fechado.",
            "Check that every opened symbol is also closed.",
            "Comprueba que cada símbolo abierto también se cierre.",
        );
        self.erro("PTG-0102", faixa, &titulo, msg);
        false
    }

    /// Reads the indented block that belongs to the header at `dono`.
    fn bloco(&mut self, dono: Faixa) -> Vec<Instrucao> {
        if self.kind() == &TokenKind::Recuo {
            return self.bloco_apos_quebra();
        }
        let titulo = self.t(
            "Faltou o bloco com recuo",
            "Missing indented block",
            "Falta el bloque con sangría",
        );
        let msg = self.t(
            "Escreva o que fazer nas linhas de baixo, com 4 espaços no início.",
            "Write what to do on the lines below, starting with 4 spaces.",
            "Escribe qué hacer en las líneas de abajo, con 4 espacios al inicio.",
        );
        self.erro("PTG-0109", dono, titulo, msg);
        Vec::new()
    }

    fn bloco_apos_quebra(&mut self) -> Vec<Instrucao> {
        let inicio = self.avancar().span; // Recuo
        let mut itens = Vec::new();
        self.niveis += 1;
        if self.niveis > NIVEIS_MAX {
            self.complexo_demais(inicio);
            let mut abertos = 1usize;
            while abertos > 0 && self.kind() != &TokenKind::FimArquivo {
                match self.avancar().kind {
                    TokenKind::Recuo => abertos += 1,
                    TokenKind::FimRecuo => abertos -= 1,
                    _ => {}
                }
            }
            self.niveis -= 1;
            return itens;
        }
        while !matches!(self.kind(), TokenKind::FimRecuo | TokenKind::FimArquivo) {
            if self.aceitar(&TokenKind::NovaLinha) {
                continue;
            }
            if self.kind() == &TokenKind::Recuo {
                self.recuo_inesperado();
                continue;
            }
            if self.eh_palavra(PalavraChave::Func) {
                let faixa = self.atual().span;
                let titulo = self.t(
                    "Função dentro de outro bloco",
                    "Function inside another block",
                    "Función dentro de otro bloque",
                );
                let msg = self.t(
                    "Crie funções sem espaços no início da linha.",
                    "Create functions with no spaces at the start of the line.",
                    "Crea funciones sin espacios al inicio de la línea.",
                );
                self.erro("PTG-0101", faixa, titulo, msg);
                self.funcao();
                continue;
            }
            if let Some(i) = self.instrucao() {
                itens.push(i);
            }
        }
        self.aceitar(&TokenKind::FimRecuo);
        self.niveis -= 1;
        itens
    }

    fn complexo_demais(&mut self, faixa: Faixa) {
        if self.diagnosticos.iter().any(|d| d.codigo == "PTG-0111") {
            return;
        }
        let titulo = self.t(
            "Código longo demais em um só lugar",
            "Too much code in one place",
            "Demasiado código en un solo lugar",
        );
        let msg = self.t(
            "Divida em partes menores. Guarde resultados em variáveis ou crie funções.",
            "Split it into smaller parts. Store results in variables or create functions.",
            "Divídelo en partes más pequeñas. Guarda resultados en variables o crea funciones.",
        );
        self.erro("PTG-0111", faixa, titulo, msg);
    }

    fn instrucao(&mut self) -> Option<Instrucao> {
        let tok = self.atual();
        let inicio = tok.span.inicio;
        let kind = match &tok.kind {
            TokenKind::Palavra(p) => match p {
                PalavraChave::Var | PalavraChave::Const => {
                    self.avancar();
                    self.declaracao(*p == PalavraChave::Var)
                }
                PalavraChave::Return => {
                    self.avancar();
                    self.retorno(tok.span)
                }
                PalavraChave::Break | PalavraChave::Continue => {
                    self.avancar();
                    self.fora_do_laco(tok.span);
                    Some(if *p == PalavraChave::Break {
                        InstrucaoKind::Pare
                    } else {
                        InstrucaoKind::Continue
                    })
                }
                PalavraChave::If => return self.condicional(),
                PalavraChave::While => return self.enquanto(),
                PalavraChave::For => return self.para(),
                PalavraChave::Repita => return self.repita(),
                PalavraChave::Else => {
                    let titulo = self.t(
                        "`senão` sem um `se` antes",
                        "`else` without an `if` before it",
                        "`sino` sin un `si` antes",
                    );
                    let msg = self.t(
                        "Alinhe o `senão` com o `se` a que ele pertence.",
                        "Align `else` with the `if` it belongs to.",
                        "Alinea el `sino` con el `si` al que pertenece.",
                    );
                    self.erro("PTG-0101", tok.span, titulo, msg);
                    self.pular_linha();
                    if self.kind() == &TokenKind::Recuo {
                        self.bloco_apos_quebra();
                    }
                    return None;
                }
                _ => self.expressao_ou_atribuicao(),
            },
            _ if self.eh_comando() => self.comando().map(InstrucaoKind::Expressao),
            _ => self.expressao_ou_atribuicao(),
        };
        let Some(kind) = kind else {
            self.pular_linha();
            return None;
        };
        let faixa = Faixa::nova(inicio, self.fim_anterior(tok));
        self.esperar_fim_de_linha();
        Some(self.montar(kind, faixa))
    }

    fn fim_anterior(&self, tok: &Token) -> crate::diagnostico::Posicao {
        self.tokens[self.pos.saturating_sub(1)]
            .span
            .fim
            .max_por_byte(tok.span.fim)
    }

    fn montar(&self, kind: InstrucaoKind, span: Faixa) -> Instrucao {
        Instrucao {
            kind,
            span,
            texto_origem: self
                .linhas
                .get(span.inicio.linha.saturating_sub(1))
                .map(|l| l.trim().to_owned())
                .unwrap_or_default(),
        }
    }

    fn fora_do_laco(&mut self, faixa: Faixa) {
        if self.lacos > 0 {
            return;
        }
        let titulo = self.t(
            "Palavra usada fora de uma repetição",
            "Word used outside a loop",
            "Palabra usada fuera de una repetición",
        );
        let msg = self.t(
            "Use `pare` e `continue` só dentro de `repita`, `para` ou `enquanto`.",
            "Use `break` and `continue` only inside `repeat`, `for` or `while`.",
            "Usa `rompe` y `continúa` solo dentro de `repite`, `para` o `mientras`.",
        );
        self.erro("PTG-0106", faixa, titulo, msg);
    }

    fn declaracao(&mut self, mutavel: bool) -> Option<InstrucaoKind> {
        let nome = self.nome()?;
        if !self.aceitar(&TokenKind::Igual) {
            let faixa = self.atual().span;
            let titulo = self.t(
                "Faltou o valor inicial",
                "Missing initial value",
                "Falta el valor inicial",
            );
            let msg = self.t(
                "Use `=` e um valor, por exemplo: `idade = 20`.",
                "Use `=` and a value, for example: `age = 20`.",
                "Usa `=` y un valor, por ejemplo: `edad = 20`.",
            );
            self.erro("PTG-0101", faixa, titulo, msg);
            return None;
        }
        let valor = self.valor()?;
        Some(InstrucaoKind::DeclVar {
            mutavel,
            nome,
            valor,
        })
    }

    fn retorno(&mut self, faixa: Faixa) -> Option<InstrucaoKind> {
        if !self.em_funcao {
            let titulo = self.t(
                "`retorne` fora de uma função",
                "`return` outside a function",
                "`retorna` fuera de una función",
            );
            let msg = self.t(
                "Só uma função pode devolver um valor.",
                "Only a function can return a value.",
                "Solo una función puede devolver un valor.",
            );
            self.erro("PTG-0107", faixa, titulo, msg);
        }
        if self.fim_de_linha() {
            return Some(InstrucaoKind::Retorne(None));
        }
        Some(InstrucaoKind::Retorne(Some(self.valor()?)))
    }

    fn expressao_ou_atribuicao(&mut self) -> Option<InstrucaoKind> {
        let alvo = self.expr(0)?;
        if self.kind() != &TokenKind::Igual {
            return Some(InstrucaoKind::Expressao(alvo));
        }
        let igual = self.avancar().span;
        let valor = self.valor()?;
        let (base, indice) = match alvo.kind {
            ExprKind::Indice { alvo, indice } => (*alvo, Some(*indice)),
            _ => (alvo, None),
        };
        if let ExprKind::Ident(texto) = base.kind {
            return Some(InstrucaoKind::Atribuicao {
                nome: Nome {
                    texto,
                    span: base.span,
                },
                indice,
                valor,
            });
        }
        let titulo = self.t(
            "Só dá para guardar valor em um nome",
            "A value can only be stored in a name",
            "Solo se puede guardar un valor en un nombre",
        );
        let msg = self.t(
            "À esquerda de `=` use um nome ou um item de lista. Para comparar, use `==`.",
            "Use a name or a list item before `=`. To compare, use `==`.",
            "A la izquierda de `=` usa un nombre o un elemento. Para comparar, usa `==`.",
        );
        self.erro("PTG-0108", igual, titulo, msg);
        Some(InstrucaoKind::Expressao(valor))
    }

    fn eh_comando(&self) -> bool {
        self.comandos.contains(&self.atual().span.inicio.byte)
    }

    /// Value after `=` or `retorne`. It can be a call without parentheses.
    fn valor(&mut self) -> Option<Expr> {
        if self.eh_comando() {
            self.comando()
        } else {
            self.expr(0)
        }
    }

    /// `escreva "a" b`: every value up to the end of the line goes to the function.
    fn comando(&mut self) -> Option<Expr> {
        let nome = self.nome()?;
        // `leia número "Idade?"` is `número(leia("Idade?"))`.
        let le = FuncaoNativa::buscar(self.idioma, &nome.texto) == Some(FuncaoNativa::Leia);
        let conversao = if le && self.eh_comando() {
            self.nome()
        } else {
            None
        };
        let em_itens = std::mem::replace(&mut self.em_itens, true);
        let mut args = Vec::new();
        let mut completo = true;
        while completo && !self.fim_de_linha() {
            let item = if self.eh_comando() {
                self.niveis += 1;
                let faixa = self.atual().span;
                let e = if self.niveis > NIVEIS_MAX * 2 {
                    self.complexo_demais(faixa);
                    None
                } else {
                    self.comando()
                };
                self.niveis -= 1;
                e
            } else {
                self.expr(0)
            };
            match item {
                Some(e) => args.push(e),
                None => completo = false,
            }
        }
        self.em_itens = em_itens;
        if !completo {
            return None;
        }
        let faixa = Faixa::nova(
            nome.span.inicio,
            self.tokens[self.pos.saturating_sub(1)].span.fim,
        );
        let altura = maior_altura(&args) + 1;
        let chamada = self.novo(ExprKind::Chamada { nome, args }, faixa, altura)?;
        match conversao {
            Some(nome) => self.novo(
                ExprKind::Chamada {
                    nome,
                    args: vec![chamada],
                },
                faixa,
                altura + 1,
            ),
            None => Some(chamada),
        }
    }

    /// Reads the expression of a header. On error, the block below is still read.
    fn expr_de_cabecalho(&mut self) -> Option<Expr> {
        let em_condicao = std::mem::replace(&mut self.em_condicao, true);
        let e = self.expr(0);
        self.em_condicao = em_condicao;
        if e.is_some() {
            self.esperar_fim_de_linha();
        } else {
            self.pular_linha();
        }
        e
    }

    fn condicional(&mut self) -> Option<Instrucao> {
        let palavra = self.avancar().span;
        let condicao = self.expr_de_cabecalho();
        let entao = self.bloco(palavra);
        let mut senao = None;
        if self.eh_palavra(PalavraChave::Else) {
            let faixa = self.avancar().span;
            if self.eh_palavra(PalavraChave::If) {
                self.niveis += 1;
                if self.niveis > NIVEIS_MAX {
                    self.complexo_demais(faixa);
                    self.pular_linha();
                    if self.kind() == &TokenKind::Recuo {
                        self.bloco_apos_quebra();
                    }
                } else {
                    senao = Some(self.condicional().into_iter().collect());
                }
                self.niveis -= 1;
            } else {
                self.esperar_fim_de_linha();
                senao = Some(self.bloco(faixa));
            }
        }
        let kind = InstrucaoKind::Se {
            condicao: condicao?,
            entao,
            senao,
        };
        Some(self.montar(kind, palavra))
    }

    fn enquanto(&mut self) -> Option<Instrucao> {
        let palavra = self.avancar().span;
        let condicao = self.expr_de_cabecalho();
        self.lacos += 1;
        let corpo = self.bloco(palavra);
        self.lacos -= 1;
        let kind = InstrucaoKind::Enquanto {
            condicao: condicao?,
            corpo,
        };
        Some(self.montar(kind, palavra))
    }

    fn repita(&mut self) -> Option<Instrucao> {
        let palavra = self.avancar().span;
        let vezes = self.expr(0);
        if vezes.is_none() {
            self.pular_linha();
        } else if self.eh_palavra(PalavraChave::Vezes) {
            self.avancar();
            self.esperar_fim_de_linha();
        } else {
            let faixa = self.atual().span;
            let titulo = self.t(
                "Repetição incompleta",
                "Incomplete loop",
                "Repetición incompleta",
            );
            let msg = self.t(
                "Escreva assim: `repita 3 vezes`.",
                "Write it like this: `repeat 3 times`.",
                "Escribe así: `repite 3 veces`.",
            );
            self.erro("PTG-0101", faixa, titulo, msg);
            self.pular_linha();
        }
        self.lacos += 1;
        let corpo = self.bloco(palavra);
        self.lacos -= 1;
        let kind = InstrucaoKind::Repita {
            vezes: vezes?,
            corpo,
        };
        Some(self.montar(kind, palavra))
    }

    fn para(&mut self) -> Option<Instrucao> {
        let palavra = self.avancar().span;
        let cabecalho = self.cabecalho_para();
        if cabecalho.is_none() {
            self.pular_linha();
        } else {
            self.esperar_fim_de_linha();
        }
        self.lacos += 1;
        let corpo = self.bloco(palavra);
        self.lacos -= 1;
        let (nome, inicio, fim) = cabecalho?;
        let kind = InstrucaoKind::Para {
            nome,
            inicio,
            fim,
            corpo,
        };
        Some(self.montar(kind, palavra))
    }

    fn cabecalho_para(&mut self) -> Option<(Nome, Expr, Option<Expr>)> {
        let nome = self.nome()?;
        if !self.eh_palavra(PalavraChave::In) {
            let faixa = self.atual().span;
            let titulo = self.t(
                "Repetição incompleta",
                "Incomplete loop",
                "Repetición incompleta",
            );
            let msg = self.t(
                "Escreva assim: `para n em 1 até 5` ou `para item em lista`.",
                "Write it like this: `for n in 1 to 5` or `for item in list`.",
                "Escribe así: `para n en 1 hasta 5` o `para item en lista`.",
            );
            self.erro("PTG-0101", faixa, titulo, msg);
            return None;
        }
        self.avancar();
        let inicio = self.valor()?;
        let fim = if self.eh_palavra(PalavraChave::Ate) {
            self.avancar();
            Some(self.expr(0)?)
        } else {
            None
        };
        Some((nome, inicio, fim))
    }

    fn novo(&mut self, kind: ExprKind, span: Faixa, altura: usize) -> Option<Expr> {
        if altura > ALTURA_MAX {
            self.complexo_demais(span);
            return None;
        }
        let id = self.proximo_id;
        self.proximo_id = self.proximo_id.saturating_add(1);
        Some(Expr {
            id,
            altura,
            kind,
            span,
        })
    }

    fn expr(&mut self, minimo: u8) -> Option<Expr> {
        self.niveis += 1;
        let e = if self.niveis > NIVEIS_MAX * 2 {
            let faixa = self.atual().span;
            self.complexo_demais(faixa);
            None
        } else {
            self.expr_interna(minimo)
        };
        self.niveis -= 1;
        e
    }

    fn expr_interna(&mut self, minimo: u8) -> Option<Expr> {
        let mut esq = self.prefixo()?;
        loop {
            // `lista[0]` needs the bracket next to the name: `[a [0]]` has two items.
            if self.kind() == &TokenKind::AbreColchete && self.colado() {
                self.avancar();
                let em_itens = std::mem::replace(&mut self.em_itens, false);
                let indice = self.expr(0);
                self.em_itens = em_itens;
                let indice = indice?;
                if !self.fechar(&TokenKind::FechaColchete, "]") {
                    return None;
                }
                let faixa = Faixa::nova(
                    esq.span.inicio,
                    self.tokens[self.pos.saturating_sub(1)].span.fim,
                );
                let altura = esq.altura.max(indice.altura) + 1;
                esq = self.novo(
                    ExprKind::Indice {
                        alvo: Box::new(esq),
                        indice: Box::new(indice),
                    },
                    faixa,
                    altura,
                )?;
                continue;
            }
            // In a condition nothing can be stored, so `=` also compares.
            let sinal = if self.em_condicao && self.kind() == &TokenKind::Igual {
                &TokenKind::IgualIgual
            } else {
                self.kind()
            };
            let Some((op, e, d)) = forca(sinal) else {
                break;
            };
            if e < minimo || self.menos_de_novo_item() {
                break;
            }
            self.avancar();
            let dir = self.expr(d)?;
            let faixa = Faixa::nova(esq.span.inicio, dir.span.fim);
            let altura = esq.altura.max(dir.altura) + 1;
            esq = self.novo(
                ExprKind::Binario {
                    op,
                    esq: Box::new(esq),
                    dir: Box::new(dir),
                },
                faixa,
                altura,
            )?;
        }
        Some(esq)
    }

    /// In `soma(1 -2)` the minus starts a second item. In `soma(1 - 2)` it subtracts.
    fn menos_de_novo_item(&self) -> bool {
        self.em_itens
            && self.kind() == &TokenKind::Menos
            && !self.colado()
            && self
                .tokens
                .get(self.pos + 1)
                .is_some_and(|p| p.span.inicio.byte == self.atual().span.fim.byte)
    }

    fn prefixo(&mut self) -> Option<Expr> {
        let tok = self.atual();
        let span = tok.span;
        let simples = match &tok.kind {
            TokenKind::Inteiro(v) => ExprKind::Inteiro(*v),
            TokenKind::Real(v) => ExprKind::Real(*v),
            TokenKind::Texto(s) => ExprKind::Texto(s.clone()),
            TokenKind::Palavra(PalavraChave::True) => ExprKind::Logico(true),
            TokenKind::Palavra(PalavraChave::False) => ExprKind::Logico(false),
            TokenKind::TextoInterpolado(partes) => {
                self.avancar();
                return self.texto_interpolado(partes, span);
            }
            TokenKind::Ident(nome) => {
                self.avancar();
                if self.kind() == &TokenKind::AbreParen && (self.colado() || !self.em_itens) {
                    self.avancar();
                    let (args, fim) = self.itens(&TokenKind::FechaParen, ")")?;
                    let altura = maior_altura(&args) + 1;
                    let nome = Nome {
                        texto: nome.clone(),
                        span,
                    };
                    return self.novo(
                        ExprKind::Chamada { nome, args },
                        Faixa::nova(span.inicio, fim),
                        altura,
                    );
                }
                return self.novo(ExprKind::Ident(nome.clone()), span, 1);
            }
            TokenKind::Menos | TokenKind::Palavra(PalavraChave::Not) => {
                self.avancar();
                // `não a == b` negates the comparison. `-a * b` negates only `a`.
                let (op, forca) = if tok.kind == TokenKind::Menos {
                    (OpUnario::Neg, 15)
                } else {
                    (OpUnario::Nao, 5)
                };
                let expr = self.expr(forca)?;
                let faixa = Faixa::nova(span.inicio, expr.span.fim);
                let altura = expr.altura + 1;
                return self.novo(
                    ExprKind::Unario {
                        op,
                        expr: Box::new(expr),
                    },
                    faixa,
                    altura,
                );
            }
            TokenKind::AbreParen => {
                self.avancar();
                let em_itens = std::mem::replace(&mut self.em_itens, false);
                let expr = self.expr(0);
                self.em_itens = em_itens;
                let mut expr = expr?;
                if !self.fechar(&TokenKind::FechaParen, ")") {
                    return None;
                }
                expr.span = Faixa::nova(
                    span.inicio,
                    self.tokens[self.pos.saturating_sub(1)].span.fim,
                );
                return Some(expr);
            }
            TokenKind::AbreColchete => {
                self.avancar();
                let (itens, fim) = self.itens(&TokenKind::FechaColchete, "]")?;
                let altura = maior_altura(&itens) + 1;
                return self.novo(
                    ExprKind::Lista(itens),
                    Faixa::nova(span.inicio, fim),
                    altura,
                );
            }
            _ => {
                let titulo = self.t("Falta um valor", "Missing value", "Falta un valor");
                let msg = self.t(
                    "Esperávamos um número, um texto entre aspas ou um nome aqui.",
                    "We expected a number, a quoted text or a name here.",
                    "Esperábamos un número, un texto entre comillas o un nombre aquí.",
                );
                self.erro("PTG-0105", span, titulo, msg);
                return None;
            }
        };
        self.avancar();
        self.novo(simples, span, 1)
    }

    /// Reads values separated by spaces up to `fecha`.
    fn itens(
        &mut self,
        fecha: &TokenKind,
        simbolo: &str,
    ) -> Option<(Vec<Expr>, crate::diagnostico::Posicao)> {
        let em_itens = std::mem::replace(&mut self.em_itens, true);
        let mut itens = Vec::new();
        let mut completo = true;
        while self.kind() != fecha {
            if matches!(
                self.kind(),
                TokenKind::FimArquivo
                    | TokenKind::NovaLinha
                    | TokenKind::FechaParen
                    | TokenKind::FechaColchete
            ) {
                break;
            }
            if let Some(e) = self.expr(0) {
                itens.push(e);
            } else {
                completo = false;
                break;
            }
        }
        self.em_itens = em_itens;
        if !completo || !self.fechar(fecha, simbolo) {
            return None;
        }
        Some((itens, self.tokens[self.pos.saturating_sub(1)].span.fim))
    }

    fn texto_interpolado(&mut self, partes: &'a [ParteTextoLex], span: Faixa) -> Option<Expr> {
        let mut saida = Vec::new();
        let mut altura = 0;
        for parte in partes {
            match parte {
                ParteTextoLex::Literal(s) => saida.push(ParteTexto::Literal(s.clone())),
                ParteTextoLex::Expr(tokens) => {
                    let fora = std::mem::replace(&mut self.tokens, tokens);
                    let pos = std::mem::take(&mut self.pos);
                    let em_itens = std::mem::replace(&mut self.em_itens, false);
                    let mut expr = self.expr(0);
                    if expr.is_some() && self.kind() != &TokenKind::FimArquivo {
                        self.esperar_fim_de_linha();
                        expr = None;
                    }
                    self.tokens = fora;
                    self.pos = pos;
                    self.em_itens = em_itens;
                    let expr = expr?;
                    altura = altura.max(expr.altura);
                    saida.push(ParteTexto::Expr(expr));
                }
            }
        }
        self.novo(ExprKind::TextoInterpolado(saida), span, altura + 1)
    }
}

fn maior_altura(itens: &[Expr]) -> usize {
    itens.iter().map(|i| i.altura).max().unwrap_or(0)
}

/// Binding strength of each operator: left and right.
fn forca(kind: &TokenKind) -> Option<(OpBinario, u8, u8)> {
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

    fn codigos(src: &str) -> Vec<&'static str> {
        analisar(&lexar(src), src)
            .diagnosticos
            .iter()
            .map(|d| d.codigo)
            .collect()
    }

    fn args(src: &str) -> usize {
        let sin = analisar(&lexar(src), src);
        assert!(sin.diagnosticos.is_empty(), "{:?}", sin.diagnosticos);
        match &sin.programa.itens[0] {
            Item::Instrucao(i) => match &i.kind {
                InstrucaoKind::Expressao(Expr {
                    kind: ExprKind::Chamada { args, .. },
                    ..
                }) => args.len(),
                outro => panic!("{outro:?}"),
            },
            outro => panic!("{outro:?}"),
        }
    }

    #[test]
    fn spaces_separate_items_and_minus_is_clear() {
        assert_eq!(args("f(1 2)\n"), 2);
        assert_eq!(args("f(1 -2)\n"), 2);
        assert_eq!(args("f(1 - 2)\n"), 1);
        assert_eq!(args("f(1-2)\n"), 1);
        assert_eq!(args("f(a [0])\n"), 2);
        assert_eq!(args("f(a[0])\n"), 1);
        assert_eq!(args("f(a (b))\n"), 2);
        assert_eq!(args("f (a b)\n"), 2);
        assert_eq!(args("f 1 2\n"), 2);
        assert_eq!(args("f 1 -2\n"), 2);
        assert_eq!(args("f -2\n"), 1);
        assert_eq!(args("f 1 - 2\n"), 1);
        assert_eq!(args("f [1 2] a[0]\n"), 2);
        assert_eq!(args("f (1 + 2) * 3\n"), 1);
        assert_eq!(args("f (a) b\n"), 2);
        assert_eq!(args("escreva\n"), 0);
    }

    #[test]
    fn reads_nested_blocks() {
        let src = "se falso\n    f()\nsenão se verdadeiro\n    para i em 1 até 3\n        f(i)\nsenão\n    f(0)\n";
        assert!(codigos(src).is_empty(), "{:?}", codigos(src));
    }

    #[test]
    fn one_mistake_gives_one_message() {
        assert_eq!(codigos("se = \n    f()\n    g()\n"), ["PTG-0105"]);
        assert_eq!(codigos("se x\nf()\n"), ["PTG-0109"]);
        assert_eq!(codigos("f()\n    g()\n"), ["PTG-0110"]);
        assert_eq!(codigos("pare\n"), ["PTG-0106"]);
        assert_eq!(codigos("retorne 1\n"), ["PTG-0107"]);
        assert_eq!(codigos("1 + 2 = 3\n"), ["PTG-0108"]);
        assert_eq!(codigos("repita 3\n    f()\n"), ["PTG-0101"]);
        assert_eq!(codigos("x y = 3\n"), ["PTG-0101"]);
        assert!(codigos("se x = 1 e (y = 2)\n    f()\n").is_empty());
        assert_eq!(codigos("senão\n    f()\n"), ["PTG-0101"]);
        assert_eq!(codigos("f(1\n"), ["PTG-0102"]);
    }

    #[test]
    fn long_code_gives_a_friendly_limit() {
        let soma = format!("f(1{})\n", " + 1".repeat(20_000));
        assert_eq!(codigos(&soma), ["PTG-0111"]);
        let parenteses = format!("f({}1{})\n", "(".repeat(20_000), ")".repeat(20_000));
        assert_eq!(codigos(&parenteses), ["PTG-0111"]);
        let mut blocos = String::new();
        for n in 0..500 {
            blocos.push_str(&format!("{}se x\n", " ".repeat(n)));
        }
        blocos.push_str(&format!("{}f()\n", " ".repeat(500)));
        assert_eq!(codigos(&blocos), ["PTG-0111"]);
        let mut cadeia = String::from("se x\n    f()\n");
        cadeia.push_str(&"senão se x\n    f()\n".repeat(40));
        assert!(codigos(&cadeia).is_empty());
    }
}
