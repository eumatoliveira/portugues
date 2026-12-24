//! Multilingual UTF-8 lexer for Português (PT/EN/ES) with NFC normalization,
//! UAX #31 identifiers, and UTS #39 confusable/mixed-script warnings.
//! Analisador léxico multilíngue UTF-8 com normalização NFC, identificadores
//! UAX #31 e avisos de segurança UTS #39.

use std::collections::{BTreeMap, BTreeSet};

use unicode_ident::{is_xid_continue, is_xid_start};
use unicode_security::{skeleton, MixedScript};

use crate::diagnostico::{texto_local, Diagnostico, Faixa, Posicao};
use crate::idioma::{normalizar_nfc, Idioma, PalavraChave};

/// Maximum integer literal safely representable in IEEE-754 double (`2^53 - 1`).
/// Maior inteiro literal seguro em double IEEE-754 (`2^53 - 1`).
pub const MAX_INTEIRO_SEGURO: i64 = (1_i64 << 53) - 1;

/// Token payload independent of surface language.
#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    /// Localized keyword mapped to its canonical form.
    Palavra(PalavraChave),
    /// User identifier normalized to Unicode NFC.
    Ident(String),
    /// Integer literal within safe 53-bit range.
    Inteiro(i64),
    /// Floating-point literal.
    Real(f64),
    /// Plain text literal without interpolation.
    Texto(String),
    /// Text literal containing `{expression}` segments.
    TextoInterpolado(Vec<ParteTextoLex>),
    /// `+`
    Mais,
    /// `-`
    Menos,
    /// `*`
    Asterisco,
    /// `/`
    Barra,
    /// `%`
    Porcento,
    /// `=`
    Igual,
    /// `==`
    IgualIgual,
    /// `!=`
    Diferente,
    /// `<`
    Menor,
    /// `<=`
    MenorIgual,
    /// `>`
    Maior,
    /// `>=`
    MaiorIgual,
    /// `(`
    AbreParen,
    /// `)`
    FechaParen,
    /// `[`
    AbreColchete,
    /// `]`
    FechaColchete,
    /// Start of an indented block.
    Recuo,
    /// End of an indented block.
    FimRecuo,
    /// Significant statement-terminating newline.
    NovaLinha,
    /// End of file.
    FimArquivo,
}

/// Segment inside an interpolated string token.
#[derive(Debug, Clone, PartialEq)]
pub enum ParteTextoLex {
    /// Literal characters.
    Literal(String),
    /// Tokens of the expression inside `{...}`, ending with `FimArquivo`.
    Expr(Vec<Token>),
}

/// Single token with exact source span.
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    /// Token variant.
    pub kind: TokenKind,
    /// Source span (1-based line/col + UTF-8 byte offsets).
    pub span: Faixa,
}

/// Output of lexical analysis.
#[derive(Debug, Clone)]
pub struct ResultadoLexico {
    /// Active surface language detected from the header directive (default PT).
    pub idioma: Idioma,
    /// Exact span of the language directive, if present.
    pub span_diretiva: Option<Faixa>,
    /// Produced tokens ending with `TokenKind::FimArquivo`.
    pub tokens: Vec<Token>,
    /// Diagnostics (errors and UTS #39 warnings).
    pub diagnosticos: Vec<Diagnostico>,
}

/// Tokenizes `fonte` with zero panics on arbitrary UTF-8 input.
/// Tokeniza `fonte` sem entrar em pânico com qualquer entrada UTF-8.
pub fn lexar(fonte: &str) -> ResultadoLexico {
    let mut lexer = Lexer::new(fonte);
    lexer.executar();
    lexer.concluir()
}

struct Lexer<'a> {
    fonte: &'a str,
    pos: usize,
    linha: usize,
    coluna: usize,
    idioma: Idioma,
    span_diretiva: Option<Faixa>,
    viu_codigo: bool,
    paren_depth: usize,
    colchete_depth: usize,
    /// Open indentation widths. The outermost level is always zero.
    recuos: Vec<usize>,
    /// True until the first token of the current line is found.
    inicio_linha: bool,
    /// Interpolation nesting: zero outside texts.
    dentro_texto: usize,
    simbolos_avisados: BTreeSet<char>,
    tokens: Vec<Token>,
    diagnosticos: Vec<Diagnostico>,
    ident_skeletons: BTreeMap<String, String>,
    ident_avisos_mixed: BTreeSet<String>,
    ident_avisos_confus: BTreeSet<(String, String)>,
}

impl<'a> Lexer<'a> {
    fn new(fonte: &'a str) -> Self {
        Self {
            fonte,
            pos: 0,
            linha: 1,
            coluna: 1,
            idioma: Idioma::Pt,
            span_diretiva: None,
            viu_codigo: false,
            paren_depth: 0,
            colchete_depth: 0,
            recuos: vec![0],
            inicio_linha: true,
            dentro_texto: 0,
            simbolos_avisados: BTreeSet::new(),
            tokens: Vec::new(),
            diagnosticos: Vec::new(),
            ident_skeletons: BTreeMap::new(),
            ident_avisos_mixed: BTreeSet::new(),
            ident_avisos_confus: BTreeSet::new(),
        }
    }

    fn posicao(&self) -> Posicao {
        Posicao {
            linha: self.linha,
            coluna: self.coluna,
            byte: self.pos,
        }
    }

    fn restante(&self) -> &'a str {
        &self.fonte[self.pos..]
    }

    fn peek(&self) -> Option<char> {
        self.restante().chars().next()
    }

    fn peek_n(&self, n: usize) -> Option<char> {
        self.restante().chars().nth(n)
    }

    fn avancar(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += ch.len_utf8();
        if ch == '\n' {
            self.linha += 1;
            self.coluna = 1;
        } else {
            self.coluna += 1;
        }
        Some(ch)
    }

    fn pular_espacos_linha(&mut self) {
        while let Some(ch) = self.peek() {
            if ch == ' ' || ch == '\t' || ch == '\r' {
                self.avancar();
            } else {
                break;
            }
        }
    }

    fn token_pede_continuacao(kind: &TokenKind) -> bool {
        matches!(
            kind,
            TokenKind::Mais
                | TokenKind::Menos
                | TokenKind::Asterisco
                | TokenKind::Barra
                | TokenKind::Porcento
                | TokenKind::Igual
                | TokenKind::IgualIgual
                | TokenKind::Diferente
                | TokenKind::Menor
                | TokenKind::MenorIgual
                | TokenKind::Maior
                | TokenKind::MaiorIgual
                | TokenKind::AbreParen
                | TokenKind::AbreColchete
                | TokenKind::Palavra(
                    PalavraChave::And
                        | PalavraChave::Or
                        | PalavraChave::Not
                        | PalavraChave::In
                        | PalavraChave::Ate
                )
        )
    }

    /// Inside brackets or after an operator, the next line is the same statement.
    fn linha_continua(&self) -> bool {
        self.paren_depth > 0
            || self.colchete_depth > 0
            || self
                .tokens
                .last()
                .is_some_and(|t| Self::token_pede_continuacao(&t.kind))
    }

    /// Compares the indentation of the line with the open blocks.
    fn ajustar_recuo(&mut self) {
        let inicio = self.fonte[..self.pos].rfind('\n').map_or(0, |i| i + 1);
        let largura = self.fonte[inicio..self.pos]
            .chars()
            .skip_while(|c| *c == '\u{feff}')
            .take_while(|c| *c == ' ' || *c == '\t')
            .fold(0, |n, c| if c == '\t' { (n / 4 + 1) * 4 } else { n + 1 });
        let aqui = self.posicao();
        let faixa = Faixa::nova(aqui, aqui);
        if largura > self.recuos.last().copied().unwrap_or(0) {
            self.recuos.push(largura);
            self.tokens.push(Token {
                kind: TokenKind::Recuo,
                span: faixa,
            });
            return;
        }
        while self.recuos.len() > 1 && self.recuos.last().is_some_and(|r| *r > largura) {
            self.recuos.pop();
            self.tokens.push(Token {
                kind: TokenKind::FimRecuo,
                span: faixa,
            });
        }
        if self.recuos.last().is_some_and(|r| *r != largura) {
            self.diagnosticos.push(Diagnostico::erro(
                "PTG-0110",
                faixa,
                texto_local(
                    self.idioma,
                    "Recuo não combina com as linhas acima",
                    "Indentation does not match the lines above",
                    "La sangría no coincide con las líneas de arriba",
                ),
                texto_local(
                    self.idioma,
                    "Alinhe esta linha com o bloco a que ela pertence. Use 4 espaços por nível.",
                    "Align this line with its block. Use 4 spaces per level.",
                    "Alinea esta línea con su bloque. Usa 4 espacios por nivel.",
                ),
            ));
        }
    }

    /// Explains, once per symbol, why a symbol from other languages is not needed.
    fn simbolo_dispensado(&mut self, simbolo: char, qtd: usize) {
        let ini = self.posicao();
        for _ in 0..qtd {
            self.avancar();
        }
        let fim = self.posicao();
        if !self.simbolos_avisados.insert(simbolo) {
            return;
        }
        let (pt, en, es) = match simbolo {
            '{' | '}' => (
                "Blocos não usam chaves. Coloque 4 espaços no início das linhas de dentro.",
                "Blocks do not use braces. Start the inner lines with 4 spaces.",
                "Los bloques no usan llaves. Empieza las líneas de dentro con 4 espacios.",
            ),
            ',' => (
                "Separe os itens com espaço: `soma(1 2)`. Em número decimal, use ponto: `7.5`.",
                "Separate items with a space: `sum(1 2)`. For decimals, use a dot: `7.5`.",
                "Separa los elementos con espacio: `suma(1 2)`. En decimales, usa punto: `7.5`.",
            ),
            ';' => (
                "Escreva uma instrução em cada linha.",
                "Write one statement per line.",
                "Escribe una instrucción en cada línea.",
            ),
            '.' => (
                "Para contar, use a palavra `até`: `para n em 1 até 5`.",
                "To count, use the word `to`: `for n in 1 to 5`.",
                "Para contar, usa la palabra `hasta`: `para n en 1 hasta 5`.",
            ),
            _ => (
                "Não é preciso escrever o tipo. A linguagem descobre sozinha.",
                "You do not need to write the type. The language finds it.",
                "No hace falta escribir el tipo. El lenguaje lo descubre.",
            ),
        };
        let visto = &self.fonte[ini.byte..fim.byte];
        self.diagnosticos.push(Diagnostico::erro(
            "PTG-0010",
            Faixa::nova(ini, fim),
            match self.idioma {
                Idioma::Pt => format!("O símbolo `{visto}` não é necessário"),
                Idioma::En => format!("The symbol `{visto}` is not needed"),
                Idioma::Es => format!("El símbolo `{visto}` no es necesario"),
            },
            texto_local(self.idioma, pt, en, es),
        ));
    }

    fn emitir_nova_linha(&mut self, inicio: Posicao, fim: Posicao) {
        if self.linha_continua() {
            return;
        }
        match self.tokens.last() {
            None => return,
            Some(t) if t.kind == TokenKind::NovaLinha => return,
            Some(_) => {}
        }
        self.tokens.push(Token {
            kind: TokenKind::NovaLinha,
            span: Faixa::nova(inicio, fim),
        });
    }

    fn executar(&mut self) {
        // Handle optional UTF-8 BOM gracefully / Ignora BOM UTF-8 se existir.
        if self.restante().starts_with('\u{feff}') {
            self.avancar();
        }

        while let Some(ch) = self.peek() {
            if ch == ' ' || ch == '\t' || ch == '\r' {
                self.avancar();
                continue;
            }
            if ch == '\n' {
                let ini = self.posicao();
                self.avancar();
                let fim = self.posicao();
                self.emitir_nova_linha(ini, fim);
                self.inicio_linha = true;
                continue;
            }
            if ch == '/' && self.peek_n(1) == Some('/') {
                while let Some(c) = self.peek() {
                    if c == '\n' {
                        break;
                    }
                    self.avancar();
                }
                continue;
            }
            if ch == '/' && self.peek_n(1) == Some('*') {
                self.ler_comentario_bloco();
                continue;
            }

            // Detect top-of-file or misplaced language directive (`idioma ...` / `language ...`).
            // Detecta diretiva de idioma no topo ou fora de posição.
            if self.coluna_eh_inicio_linha_logica() && self.tentar_diretiva_idioma() {
                continue;
            }

            self.viu_codigo = true;
            if std::mem::take(&mut self.inicio_linha)
                && self.dentro_texto == 0
                && !self.linha_continua()
            {
                self.ajustar_recuo();
            }

            match ch {
                '"' => self.ler_texto(),
                '0'..='9' => self.ler_numero(),
                '+' => self.emitir_simples(TokenKind::Mais, 1),
                '-' if self.peek_n(1) == Some('>') => self.simbolo_dispensado('>', 2),
                '-' => self.emitir_simples(TokenKind::Menos, 1),
                '*' => self.emitir_simples(TokenKind::Asterisco, 1),
                '/' => self.emitir_simples(TokenKind::Barra, 1),
                '%' => self.emitir_simples(TokenKind::Porcento, 1),
                '=' => {
                    if self.peek_n(1) == Some('=') {
                        self.emitir_simples(TokenKind::IgualIgual, 2);
                    } else {
                        self.emitir_simples(TokenKind::Igual, 1);
                    }
                }
                '!' => {
                    if self.peek_n(1) == Some('=') {
                        self.emitir_simples(TokenKind::Diferente, 2);
                    } else {
                        let ini = self.posicao();
                        self.avancar();
                        let fim = self.posicao();
                        self.diagnosticos.push(
                            Diagnostico::erro(
                                "PTG-0001",
                                Faixa::nova(ini, fim),
                                texto_local(
                                    self.idioma,
                                    "Caractere inesperado",
                                    "Unexpected character",
                                    "Carácter inesperado",
                                ),
                                texto_local(
                                    self.idioma,
                                    "Use `não` para negar ou `!=` para comparar diferença.",
                                    "Use `not` for negation or `!=` to compare inequality.",
                                    "Usa `no` para negar o `!=` para comparar desigualdad.",
                                ),
                            )
                            .com_sugestao(texto_local(
                                self.idioma,
                                "não condicao",
                                "not condition",
                                "no condicion",
                            )),
                        );
                    }
                }
                '<' => {
                    if self.peek_n(1) == Some('=') {
                        self.emitir_simples(TokenKind::MenorIgual, 2);
                    } else {
                        self.emitir_simples(TokenKind::Menor, 1);
                    }
                }
                '>' => {
                    if self.peek_n(1) == Some('=') {
                        self.emitir_simples(TokenKind::MaiorIgual, 2);
                    } else {
                        self.emitir_simples(TokenKind::Maior, 1);
                    }
                }
                '.' => {
                    let qtd = self
                        .restante()
                        .chars()
                        .take_while(|c| matches!(c, '.' | '='))
                        .count();
                    self.simbolo_dispensado('.', qtd);
                }
                '(' => {
                    self.paren_depth += 1;
                    self.emitir_simples(TokenKind::AbreParen, 1);
                }
                ')' => {
                    self.paren_depth = self.paren_depth.saturating_sub(1);
                    self.emitir_simples(TokenKind::FechaParen, 1);
                }
                '{' | '}' | ',' | ';' | ':' => self.simbolo_dispensado(ch, 1),
                '[' => {
                    self.colchete_depth += 1;
                    self.emitir_simples(TokenKind::AbreColchete, 1);
                }
                ']' => {
                    self.colchete_depth = self.colchete_depth.saturating_sub(1);
                    self.emitir_simples(TokenKind::FechaColchete, 1);
                }
                c if c == '_' || is_xid_start(c) => self.ler_ident_ou_palavra(),
                c => {
                    let ini = self.posicao();
                    self.avancar();
                    let fim = self.posicao();
                    self.diagnosticos.push(Diagnostico::erro(
                        "PTG-0001",
                        Faixa::nova(ini, fim),
                        texto_local(
                            self.idioma,
                            "Caractere inválido",
                            "Invalid character",
                            "Carácter inválido",
                        ),
                        match self.idioma {
                            Idioma::Pt => format!("O símbolo `{c}` não faz parte da linguagem."),
                            Idioma::En => format!("The symbol `{c}` is not part of the language."),
                            Idioma::Es => format!("El símbolo `{c}` no forma parte del lenguaje."),
                        },
                    ));
                }
            }
        }

        let eof = self.posicao();
        if self.dentro_texto == 0 {
            // A file may end without a final line break / O arquivo pode terminar sem quebra.
            if self
                .tokens
                .last()
                .is_some_and(|t| t.kind != TokenKind::NovaLinha)
            {
                self.tokens.push(Token {
                    kind: TokenKind::NovaLinha,
                    span: Faixa::nova(eof, eof),
                });
            }
            for _ in 1..self.recuos.len() {
                self.tokens.push(Token {
                    kind: TokenKind::FimRecuo,
                    span: Faixa::nova(eof, eof),
                });
            }
        }
        self.tokens.push(Token {
            kind: TokenKind::FimArquivo,
            span: Faixa::nova(eof, eof),
        });
    }

    fn coluna_eh_inicio_linha_logica(&self) -> bool {
        matches!(
            self.tokens.last().map(|t| &t.kind),
            None | Some(TokenKind::NovaLinha | TokenKind::FimRecuo)
        ) && self.dentro_texto == 0
    }

    /// Checks whether the current line is strictly `<idioma|language> <nome>` (with optional comment).
    fn tentar_diretiva_idioma(&mut self) -> bool {
        let rest = self.restante();
        let line_end = rest.find('\n').unwrap_or(rest.len());
        let raw_line = &rest[..line_end];
        let without_comment = match raw_line.find("//") {
            Some(idx) => &raw_line[..idx],
            None => raw_line,
        };
        let trimmed = without_comment.trim();
        let mut parts = trimmed.split_whitespace();
        let (Some(head), Some(arg), None) = (parts.next(), parts.next(), parts.next()) else {
            return false;
        };
        let head_low = head.to_ascii_lowercase();
        if head_low != "idioma" && head_low != "language" {
            return false;
        }
        // Reject patterns that look like assignments or declarations (already excluded by `None` above).
        let arg_nfc = normalizar_nfc(arg).to_lowercase();
        let ini = self.posicao();
        let directive_len = trimmed.len();
        for _ in 0..raw_line[..raw_line.find(trimmed).unwrap_or(0) + directive_len]
            .chars()
            .count()
        {
            self.avancar();
        }
        let fim = self.posicao();
        let span = Faixa::nova(ini, fim);

        let detected = match (head_low.as_str(), arg_nfc.as_str()) {
            ("idioma", "português" | "portugues") => Some(Idioma::Pt),
            ("language", "english") => Some(Idioma::En),
            ("idioma", "español" | "espanol") => Some(Idioma::Es),
            _ => None,
        };

        if self.viu_codigo || self.span_diretiva.is_some() {
            self.diagnosticos.push(Diagnostico::erro(
                "PTG-0009",
                span,
                texto_local(
                    self.idioma,
                    "Diretiva de idioma fora do topo",
                    "Language directive not at top of file",
                    "Directiva de idioma fuera del inicio",
                ),
                texto_local(
                    self.idioma,
                    "A linha de idioma só pode aparecer uma vez, antes do código.",
                    "The language directive can only appear once, before any code.",
                    "La directiva de idioma solo puede aparecer una vez, antes del código.",
                ),
            ));
            return true;
        }

        match detected {
            Some(idioma) => {
                self.idioma = idioma;
                self.span_diretiva = Some(span);
            }
            None => {
                self.diagnosticos.push(
                    Diagnostico::erro(
                        "PTG-0009",
                        span,
                        "Diretiva de idioma inválida",
                        format!("Idioma desconhecido: `{arg}`."),
                    )
                    .com_sugestao(
                        "Use `idioma português`, `language english` ou `idioma español`.",
                    ),
                );
            }
        }
        self.pular_espacos_linha();
        true
    }

    fn emitir_simples(&mut self, kind: TokenKind, qtd: usize) {
        let ini = self.posicao();
        for _ in 0..qtd {
            self.avancar();
        }
        let fim = self.posicao();
        self.tokens.push(Token {
            kind,
            span: Faixa::nova(ini, fim),
        });
    }

    fn ler_comentario_bloco(&mut self) {
        let ini = self.posicao();
        self.avancar(); // '/'
        self.avancar(); // '*'
        while let Some(c) = self.peek() {
            if c == '*' && self.peek_n(1) == Some('/') {
                self.avancar();
                self.avancar();
                return;
            }
            self.avancar();
        }
        let fim = self.posicao();
        self.diagnosticos.push(Diagnostico::erro(
            "PTG-0004",
            Faixa::nova(ini, fim),
            texto_local(
                self.idioma,
                "Comentário sem fechamento",
                "Unterminated block comment",
                "Comentario sin cerrar",
            ),
            texto_local(
                self.idioma,
                "Você abriu `/*`, mas não fechou com `*/`.",
                "You opened `/*` without a closing `*/`.",
                "Abriste `/*`, pero no lo cerraste con `*/`.",
            ),
        ));
    }

    fn ler_numero(&mut self) {
        let ini = self.posicao();
        let inicio_byte = self.pos;
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() {
                self.avancar();
            } else {
                break;
            }
        }

        let mut eh_real = false;
        if self.peek() == Some('.') && matches!(self.peek_n(1), Some('0'..='9')) {
            eh_real = true;
            self.avancar(); // '.'
            while let Some(c) = self.peek() {
                if c.is_ascii_digit() {
                    self.avancar();
                } else {
                    break;
                }
            }
        }

        // Catch malformed numbers with trailing identifier letters (e.g. `12abc`).
        if let Some(c) = self.peek() {
            if c == '_' || is_xid_start(c) {
                while let Some(k) = self.peek() {
                    if is_xid_continue(k) {
                        self.avancar();
                    } else {
                        break;
                    }
                }
                let fim = self.posicao();
                let bruto = &self.fonte[inicio_byte..self.pos];
                self.diagnosticos.push(Diagnostico::erro(
                    "PTG-0005",
                    Faixa::nova(ini, fim),
                    texto_local(
                        self.idioma,
                        "Número inválido",
                        "Invalid number",
                        "Número inválido",
                    ),
                    match self.idioma {
                        Idioma::Pt => format!("`{bruto}` não é um número válido."),
                        Idioma::En => format!("`{bruto}` is not a valid number."),
                        Idioma::Es => format!("`{bruto}` no es un número válido."),
                    },
                ));
                return;
            }
        }

        let fim = self.posicao();
        let bruto = &self.fonte[inicio_byte..self.pos];
        if eh_real {
            match bruto.parse::<f64>() {
                Ok(v) if v.is_finite() => self.tokens.push(Token {
                    kind: TokenKind::Real(v),
                    span: Faixa::nova(ini, fim),
                }),
                _ => self.diagnosticos.push(Diagnostico::erro(
                    "PTG-0005",
                    Faixa::nova(ini, fim),
                    texto_local(
                        self.idioma,
                        "Número real inválido",
                        "Invalid floating-point number",
                        "Número real inválido",
                    ),
                    format!("`{bruto}`."),
                )),
            }
        } else {
            match bruto.parse::<i64>() {
                Ok(v) if v <= MAX_INTEIRO_SEGURO => self.tokens.push(Token {
                    kind: TokenKind::Inteiro(v),
                    span: Faixa::nova(ini, fim),
                }),
                _ => self.diagnosticos.push(Diagnostico::erro(
                    "PTG-0005",
                    Faixa::nova(ini, fim),
                    texto_local(
                        self.idioma,
                        "Inteiro fora do limite seguro",
                        "Integer exceeds safe range",
                        "Entero fuera del límite seguro",
                    ),
                    texto_local(
                        self.idioma,
                        "No MVP em JavaScript, literais `Inteiro` vão até 9007199254740991.",
                        "In the JavaScript MVP, `Integer` literals are limited to 9007199254740991.",
                        "En el MVP de JavaScript, los literales `Entero` llegan hasta 9007199254740991.",
                    ),
                )),
            }
        }
    }

    fn ler_texto(&mut self) {
        let ini = self.posicao();
        self.avancar(); // opening '"'
        let mut partes: Vec<ParteTextoLex> = Vec::new();
        let mut atual = String::new();
        let mut tem_interpolacao = false;
        let mut fechou = false;

        while let Some(c) = self.peek() {
            match c {
                '"' => {
                    self.avancar();
                    fechou = true;
                    break;
                }
                '\n' => break,
                '\\' => {
                    let esc_ini = self.posicao();
                    self.avancar();
                    match self.avancar() {
                        Some('n') => atual.push('\n'),
                        Some('t') => atual.push('\t'),
                        Some('r') => atual.push('\r'),
                        Some('"') => atual.push('"'),
                        Some('\\') => atual.push('\\'),
                        Some('{') => atual.push('{'),
                        Some(outro) => {
                            let esc_fim = self.posicao();
                            self.diagnosticos.push(Diagnostico::erro(
                                "PTG-0003",
                                Faixa::nova(esc_ini, esc_fim),
                                texto_local(
                                    self.idioma,
                                    "Escape inválido",
                                    "Invalid escape sequence",
                                    "Escape inválido",
                                ),
                                match self.idioma {
                                    Idioma::Pt => format!(
                                        "Não conhecemos `\\{outro}`. Use \\n, \\t, \\r, \\\", \\\\ ou \\{{."
                                    ),
                                    Idioma::En => format!(
                                        "Unknown escape `\\{outro}`. Use \\n, \\t, \\r, \\\", \\\\ or \\{{."
                                    ),
                                    Idioma::Es => format!(
                                        "Escape desconocido `\\{outro}`. Usa \\n, \\t, \\r, \\\", \\\\ o \\{{."
                                    ),
                                },
                            ));
                        }
                        None => break,
                    }
                }
                '{' => {
                    tem_interpolacao = true;
                    if !atual.is_empty() {
                        partes.push(ParteTextoLex::Literal(std::mem::take(&mut atual)));
                    }
                    let brace_ini = self.posicao();
                    self.avancar(); // '{'
                    match fim_interpolacao(self.fonte, self.pos, self.dentro_texto) {
                        Some(fim) => {
                            let tokens = self.lexar_expressao(fim);
                            self.avancar(); // '}'
                            if tokens.len() == 1 {
                                let faixa = Faixa::nova(brace_ini, self.posicao());
                                self.erro_interpolacao(faixa, true);
                            }
                            partes.push(ParteTextoLex::Expr(tokens));
                        }
                        None => {
                            let faixa = Faixa::nova(brace_ini, self.posicao());
                            self.erro_interpolacao(faixa, false);
                        }
                    }
                }
                other => {
                    self.avancar();
                    atual.push(other);
                }
            }
        }

        let fim = self.posicao();
        if !fechou {
            self.diagnosticos.push(Diagnostico::erro(
                "PTG-0002",
                Faixa::nova(ini, fim),
                texto_local(
                    self.idioma,
                    "Texto sem aspas de fechamento",
                    "Unterminated text literal",
                    "Texto sin comillas de cierre",
                ),
                texto_local(
                    self.idioma,
                    "Você abriu `\"` mas não fechou antes do fim da linha.",
                    "You opened `\"` without closing it before the end of the line.",
                    "Abriste `\"` pero no lo cerraste antes del fin de la línea.",
                ),
            ));
            return;
        }

        if tem_interpolacao {
            if !atual.is_empty() {
                partes.push(ParteTextoLex::Literal(atual));
            }
            self.tokens.push(Token {
                kind: TokenKind::TextoInterpolado(partes),
                span: Faixa::nova(ini, fim),
            });
        } else {
            self.tokens.push(Token {
                kind: TokenKind::Texto(atual),
                span: Faixa::nova(ini, fim),
            });
        }
    }

    fn erro_interpolacao(&mut self, faixa: Faixa, vazia: bool) {
        let titulo = if vazia {
            texto_local(
                self.idioma,
                "Faltou o valor dentro de `{}`",
                "Missing value inside `{}`",
                "Falta el valor dentro de `{}`",
            )
        } else {
            texto_local(
                self.idioma,
                "Faltou fechar `}` dentro do texto",
                "Missing closing `}` inside text",
                "Falta cerrar `}` dentro del texto",
            )
        };
        self.diagnosticos.push(Diagnostico::erro(
            "PTG-0006",
            faixa,
            titulo,
            texto_local(
                self.idioma,
                "Escreva um nome ou uma conta: `{nome}`. Use `\\{` para mostrar a chave.",
                "Write a name or an expression: `{name}`. Use `\\{` to show the brace.",
                "Escribe un nombre o una cuenta: `{nombre}`. Usa `\\{` para mostrar la llave.",
            ),
        ));
    }

    /// Reads the expression between `{` and `}` with exact source positions.
    fn lexar_expressao(&mut self, fim: usize) -> Vec<Token> {
        let mut interno = Lexer::new(&self.fonte[..fim]);
        interno.pos = self.pos;
        interno.linha = self.linha;
        interno.coluna = self.coluna;
        interno.idioma = self.idioma;
        interno.viu_codigo = true;
        interno.dentro_texto = self.dentro_texto + 1;
        interno.ident_skeletons = std::mem::take(&mut self.ident_skeletons);
        interno.ident_avisos_mixed = std::mem::take(&mut self.ident_avisos_mixed);
        interno.ident_avisos_confus = std::mem::take(&mut self.ident_avisos_confus);
        interno.executar();
        self.pos = interno.pos;
        self.linha = interno.linha;
        self.coluna = interno.coluna;
        self.ident_skeletons = interno.ident_skeletons;
        self.ident_avisos_mixed = interno.ident_avisos_mixed;
        self.ident_avisos_confus = interno.ident_avisos_confus;
        self.diagnosticos.extend(interno.diagnosticos);
        interno.tokens
    }

    fn ler_ident_ou_palavra(&mut self) {
        let ini = self.posicao();
        let inicio_byte = self.pos;
        self.avancar();
        while let Some(c) = self.peek() {
            if is_xid_continue(c) {
                self.avancar();
            } else {
                break;
            }
        }
        let fim = self.posicao();
        let bruto = &self.fonte[inicio_byte..self.pos];
        let nfc = normalizar_nfc(bruto);
        let span = Faixa::nova(ini, fim);

        if let Some(kw) =
            PalavraChave::buscar(self.idioma, &nfc).filter(|p| self.palavra_no_lugar(*p))
        {
            self.tokens.push(Token {
                kind: TokenKind::Palavra(kw),
                span,
            });
            return;
        }

        // UTS #39 security checks on user identifiers / Verificações de segurança UTS #39.
        self.verificar_seguranca_ident(&nfc, span);

        self.tokens.push(Token {
            kind: TokenKind::Ident(nfc),
            span,
        });
    }

    /// `repita` and `vezes` are language words only in `repita 3 vezes`.
    fn palavra_no_lugar(&self, palavra: PalavraChave) -> bool {
        let resto = self.restante();
        let depois = resto.trim_start_matches([' ', '\t', '\r']);
        match palavra {
            PalavraChave::Repita => {
                self.coluna_eh_inicio_de_instrucao()
                    && !depois.starts_with(['=', '\n'])
                    && !depois.is_empty()
                    && !resto.starts_with(['(', '['])
            }
            PalavraChave::Vezes => {
                let fim = depois.is_empty() || depois.starts_with('\n') || depois.starts_with("//");
                fim && self
                    .tokens
                    .iter()
                    .rposition(|t| {
                        matches!(
                            t.kind,
                            TokenKind::NovaLinha | TokenKind::Recuo | TokenKind::FimRecuo
                        )
                    })
                    .map_or(self.tokens.first(), |i| self.tokens.get(i + 1))
                    .is_some_and(|t| t.kind == TokenKind::Palavra(PalavraChave::Repita))
                    && self
                        .tokens
                        .last()
                        .is_some_and(|t| t.kind != TokenKind::Palavra(PalavraChave::Repita))
            }
            _ => true,
        }
    }

    fn coluna_eh_inicio_de_instrucao(&self) -> bool {
        self.dentro_texto == 0 && crate::comandos::comeca_linha(&self.tokens, self.tokens.len())
    }

    fn verificar_seguranca_ident(&mut self, nome: &str, span: Faixa) {
        if !nome.is_single_script() && self.ident_avisos_mixed.insert(nome.to_owned()) {
            self.diagnosticos.push(Diagnostico::aviso(
                "PTG-0008",
                span,
                texto_local(
                    self.idioma,
                    "Alfabetos misturados no identificador",
                    "Mixed scripts in identifier",
                    "Alfabetos mezclados en el identificador",
                ),
                match self.idioma {
                    Idioma::Pt => format!(
                        "O nome `{nome}` mistura alfabetos diferentes. Isso pode confundir leitores."
                    ),
                    Idioma::En => format!(
                        "The name `{nome}` mixes different Unicode scripts, which can confuse readers."
                    ),
                    Idioma::Es => format!(
                        "El nombre `{nome}` mezcla alfabetos distintos. Esto puede confundir."
                    ),
                },
            ));
        }

        let skel: String = skeleton(nome).collect();
        if let Some(anterior) = self.ident_skeletons.get(&skel) {
            if anterior != nome {
                let par = if anterior.as_str() < nome {
                    (anterior.clone(), nome.to_owned())
                } else {
                    (nome.to_owned(), anterior.clone())
                };
                if self.ident_avisos_confus.insert(par) {
                    self.diagnosticos.push(Diagnostico::aviso(
                        "PTG-0007",
                        span,
                        texto_local(
                            self.idioma,
                            "Identificador parecido com outro",
                            "Confusable identifier",
                            "Identificador parecido a otro",
                        ),
                        match self.idioma {
                            Idioma::Pt => format!(
                                "`{nome}` se parece muito com `{anterior}`. Use nomes claramente diferentes."
                            ),
                            Idioma::En => format!(
                                "`{nome}` looks visually similar to `{anterior}`. Use clearly distinct names."
                            ),
                            Idioma::Es => format!(
                                "`{nome}` se parece mucho a `{anterior}`. Usa nombres claramente distintos."
                            ),
                        },
                    ));
                }
            }
        } else {
            self.ident_skeletons.insert(skel, nome.to_owned());
        }
    }

    fn concluir(self) -> ResultadoLexico {
        ResultadoLexico {
            idioma: self.idioma,
            span_diretiva: self.span_diretiva,
            tokens: self.tokens,
            diagnosticos: self.diagnosticos,
        }
    }
}

/// Maximum number of texts inside texts.
const INTERPOLACOES_MAX: usize = 8;

/// Byte offset of the `}` that closes an interpolation, skipping inner texts.
fn fim_interpolacao(fonte: &str, inicio: usize, nivel: usize) -> Option<usize> {
    if nivel >= INTERPOLACOES_MAX {
        return None;
    }
    let bytes = fonte.as_bytes();
    let mut i = inicio;
    while let Some(b) = bytes.get(i) {
        match b {
            b'}' => return Some(i),
            b'\n' => return None,
            b'"' => i = fim_texto(fonte, i + 1, nivel + 1)?,
            _ => {}
        }
        i += 1;
    }
    None
}

/// Byte offset of the `"` that closes a text.
fn fim_texto(fonte: &str, inicio: usize, nivel: usize) -> Option<usize> {
    let bytes = fonte.as_bytes();
    let mut i = inicio;
    while let Some(b) = bytes.get(i) {
        match b {
            b'"' => return Some(i),
            b'\n' => return None,
            b'\\' => i += 1,
            b'{' => i = fim_interpolacao(fonte, i + 1, nivel)?,
            _ => {}
        }
        i += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multilingual_directives_and_keywords_produce_same_canonical_tokens() {
        let pt = lexar("idioma português\nfuncao soma(a)\n    retorne a\n");
        let en = lexar("language english\nfunction soma(a)\n    return a\n");
        let es = lexar("idioma español\nfuncion soma(a)\n    retorna a\n");
        assert_eq!(pt.idioma, Idioma::Pt);
        assert_eq!(en.idioma, Idioma::En);
        assert_eq!(es.idioma, Idioma::Es);
        assert!(pt.diagnosticos.is_empty());
        assert!(en.diagnosticos.is_empty());
        assert!(es.diagnosticos.is_empty());

        let kws = |r: &ResultadoLexico| -> Vec<PalavraChave> {
            r.tokens
                .iter()
                .filter_map(|t| match t.kind {
                    TokenKind::Palavra(p) => Some(p),
                    _ => None,
                })
                .collect()
        };
        assert_eq!(kws(&pt), vec![PalavraChave::Func, PalavraChave::Return]);
        assert_eq!(kws(&en), kws(&pt));
        assert_eq!(kws(&es), kws(&pt));
    }

    #[test]
    fn y_is_free_identifier_in_portuguese_and_keyword_in_spanish() {
        let pt = lexar("variável y = 10");
        assert!(matches!(pt.tokens[1].kind, TokenKind::Ident(ref s) if s == "y"));
        let es = lexar("idioma español\nverdadero y falso");
        assert!(matches!(
            es.tokens[1].kind,
            TokenKind::Palavra(PalavraChave::And)
        ));
    }

    #[test]
    fn nfc_normalizes_composed_and_decomposed_identifiers() {
        let comp = lexar("constante m\u{00e9}dia = 1");
        let decomp = lexar("constante me\u{0301}dia = 1");
        assert_eq!(comp.tokens[1].kind, decomp.tokens[1].kind);
    }

    #[test]
    fn indentation_opens_and_closes_blocks() {
        let r = lexar("se x\n    a()\n\n    // nota\n    b()\nc()");
        assert!(r.diagnosticos.is_empty(), "{:?}", r.diagnosticos);
        let conta = |k: TokenKind| r.tokens.iter().filter(|t| t.kind == k).count();
        assert_eq!(conta(TokenKind::Recuo), 1);
        assert_eq!(conta(TokenKind::FimRecuo), 1);
        let torto = lexar("se x\n    a()\n  b()\n");
        assert_eq!(torto.diagnosticos[0].codigo, "PTG-0110");
    }

    #[test]
    fn symbols_from_other_languages_are_explained_once() {
        let r = lexar("função f(a: Inteiro, b) -> Inteiro { x; y; 1..=2 }");
        assert!(r.diagnosticos.iter().all(|d| d.codigo == "PTG-0010"));
        assert_eq!(r.diagnosticos.len(), 7);
    }

    #[test]
    fn detects_mixed_script_and_confusable_warnings() {
        // Cyrillic 'а' (U+0430) vs Latin 'a' (U+0061)
        let r = lexar("constante data = 1\nconstante d\u{0430}ta = 2\n");
        let codigos: Vec<&str> = r.diagnosticos.iter().map(|d| d.codigo).collect();
        assert!(codigos.contains(&"PTG-0008"), "codes={codigos:?}");
        assert!(codigos.contains(&"PTG-0007"), "codes={codigos:?}");
    }

    #[test]
    fn integer_overflow_and_unterminated_string_emit_catalog_codes() {
        let r = lexar("constante x = 9007199254740992\nconstante s = \"oi\n");
        let codigos: Vec<&str> = r.diagnosticos.iter().map(|d| d.codigo).collect();
        assert!(codigos.contains(&"PTG-0005"));
        assert!(codigos.contains(&"PTG-0002"));
    }

    #[test]
    fn string_interpolation_and_escapes() {
        let r = lexar("\"Olá, {nome}!\\n\\{\"");
        assert!(r.diagnosticos.is_empty());
        match &r.tokens[0].kind {
            TokenKind::TextoInterpolado(partes) => {
                assert_eq!(partes.len(), 3);
                assert_eq!(partes[0], ParteTextoLex::Literal("Olá, ".into()));
                assert!(
                    matches!(&partes[1], ParteTextoLex::Expr(t) if t[0].kind == TokenKind::Ident("nome".into()))
                );
                assert_eq!(partes[2], ParteTextoLex::Literal("!\n{".into()));
            }
            outro => panic!("unexpected token: {outro:?}"),
        }
    }

    #[test]
    fn multiline_continuation_inside_parens_and_after_operator() {
        let r = lexar("constante x = 1 +\n2\nescreva(\n  x\n)\n");
        assert!(r.diagnosticos.is_empty());
        let newlines = r
            .tokens
            .iter()
            .filter(|t| t.kind == TokenKind::NovaLinha)
            .count();
        // Only one newline separates `x = 1 + 2` from `escreva(x)` (plus trailing newline after `)`).
        assert_eq!(newlines, 2);
    }
}
