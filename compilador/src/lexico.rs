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
    /// Text literal containing `{ident}` segments.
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
    /// `->`
    Seta,
    /// `..`
    PontoPonto,
    /// `..=`
    PontoPontoIgual,
    /// `(`
    AbreParen,
    /// `)`
    FechaParen,
    /// `{`
    AbreChave,
    /// `}`
    FechaChave,
    /// `[`
    AbreColchete,
    /// `]`
    FechaColchete,
    /// `,`
    Virgula,
    /// `:`
    DoisPontos,
    /// `;`
    PontoVirgula,
    /// Significant statement-terminating newline.
    NovaLinha,
    /// End of file.
    FimArquivo,
}

/// Segment inside an interpolated string token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParteTextoLex {
    /// Literal characters.
    Literal(String),
    /// Identifier inside `{...}` with its source span.
    Ident {
        /// NFC-normalized identifier name.
        nome: String,
        /// Span covering the identifier name.
        span: Faixa,
    },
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
                | TokenKind::Seta
                | TokenKind::PontoPonto
                | TokenKind::PontoPontoIgual
                | TokenKind::Virgula
                | TokenKind::DoisPontos
                | TokenKind::AbreParen
                | TokenKind::AbreColchete
                | TokenKind::AbreChave
                | TokenKind::Palavra(
                    PalavraChave::And | PalavraChave::Or | PalavraChave::Not | PalavraChave::In
                )
        )
    }

    fn emitir_nova_linha(&mut self, inicio: Posicao, fim: Posicao) {
        if self.paren_depth > 0 || self.colchete_depth > 0 {
            return;
        }
        match self.tokens.last() {
            None => return,
            Some(t) if t.kind == TokenKind::NovaLinha => return,
            Some(t) if Self::token_pede_continuacao(&t.kind) => return,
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

            match ch {
                '"' => self.ler_texto(),
                '0'..='9' => self.ler_numero(),
                '+' => self.emitir_simples(TokenKind::Mais, 1),
                '-' => {
                    if self.peek_n(1) == Some('>') {
                        self.emitir_simples(TokenKind::Seta, 2);
                    } else {
                        self.emitir_simples(TokenKind::Menos, 1);
                    }
                }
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
                    if self.peek_n(1) == Some('.') {
                        if self.peek_n(2) == Some('=') {
                            self.emitir_simples(TokenKind::PontoPontoIgual, 3);
                        } else {
                            self.emitir_simples(TokenKind::PontoPonto, 2);
                        }
                    } else {
                        let ini = self.posicao();
                        self.avancar();
                        let fim = self.posicao();
                        self.diagnosticos.push(Diagnostico::erro(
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
                                "Encontramos um ponto `.` isolado. Para intervalos, use `..` ou `..=`.",
                                "Found an isolated `.`. For ranges, use `..` or `..=`.",
                                "Encontramos un punto `.` aislado. Para rangos, usa `..` o `..=`.",
                            ),
                        ));
                    }
                }
                '(' => {
                    self.paren_depth += 1;
                    self.emitir_simples(TokenKind::AbreParen, 1);
                }
                ')' => {
                    self.paren_depth = self.paren_depth.saturating_sub(1);
                    self.emitir_simples(TokenKind::FechaParen, 1);
                }
                '{' => self.emitir_simples(TokenKind::AbreChave, 1),
                '}' => self.emitir_simples(TokenKind::FechaChave, 1),
                '[' => {
                    self.colchete_depth += 1;
                    self.emitir_simples(TokenKind::AbreColchete, 1);
                }
                ']' => {
                    self.colchete_depth = self.colchete_depth.saturating_sub(1);
                    self.emitir_simples(TokenKind::FechaColchete, 1);
                }
                ',' => self.emitir_simples(TokenKind::Virgula, 1),
                ':' => self.emitir_simples(TokenKind::DoisPontos, 1),
                ';' => self.emitir_simples(TokenKind::PontoVirgula, 1),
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
        self.tokens.push(Token {
            kind: TokenKind::FimArquivo,
            span: Faixa::nova(eof, eof),
        });
    }

    fn coluna_eh_inicio_linha_logica(&self) -> bool {
        matches!(
            self.tokens.last().map(|t| &t.kind),
            None | Some(TokenKind::NovaLinha)
        )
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
                    let nome_ini = self.posicao();
                    let nome_byte_ini = self.pos;
                    let mut fechou_chave = false;
                    while let Some(k) = self.peek() {
                        if k == '}' {
                            fechou_chave = true;
                            break;
                        }
                        if k == '\n' || k == '"' {
                            break;
                        }
                        self.avancar();
                    }
                    let nome_fim = self.posicao();
                    let bruto = &self.fonte[nome_byte_ini..self.pos];
                    if !fechou_chave {
                        self.diagnosticos.push(Diagnostico::erro(
                            "PTG-0006",
                            Faixa::nova(brace_ini, nome_fim),
                            texto_local(
                                self.idioma,
                                "Interpolação sem fechamento",
                                "Unterminated interpolation",
                                "Interpolación sin cerrar",
                            ),
                            texto_local(
                                self.idioma,
                                "Faltou fechar `}` dentro do texto. Use `\\{` para escrever `{` literal.",
                                "Missing closing `}` inside text. Use `\\{` for a literal `{`.",
                                "Faltó cerrar `}` dentro del texto. Usa `\\{` para escribir `{` literal.",
                            ),
                        ));
                        continue;
                    }
                    self.avancar(); // '}'
                    let nome_nfc = normalizar_nfc(bruto.trim());
                    if !eh_identificador_valido(&nome_nfc) {
                        self.diagnosticos.push(Diagnostico::erro(
                            "PTG-0006",
                            Faixa::nova(nome_ini, nome_fim),
                            texto_local(
                                self.idioma,
                                "Interpolação inválida",
                                "Invalid interpolation",
                                "Interpolación inválida",
                            ),
                            texto_local(
                                self.idioma,
                                "No MVP, use apenas um nome de variável dentro de `{...}`.",
                                "In the MVP, only a single variable name is allowed inside `{...}`.",
                                "En el MVP, usa solo un nombre de variable dentro de `{...}`.",
                            ),
                        ));
                        continue;
                    }
                    partes.push(ParteTextoLex::Ident {
                        nome: nome_nfc,
                        span: Faixa::nova(nome_ini, nome_fim),
                    });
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

        if let Some(kw) = PalavraChave::buscar(self.idioma, &nfc) {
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

fn eh_identificador_valido(s: &str) -> bool {
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first == '_' || is_xid_start(first)) {
        return false;
    }
    chars.all(is_xid_continue)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multilingual_directives_and_keywords_produce_same_canonical_tokens() {
        let pt = lexar("idioma português\nfuncao soma(a: Inteiro) -> Inteiro { retorne a }\n");
        let en = lexar("language english\nfunction soma(a: Integer) -> Integer { return a }\n");
        let es = lexar("idioma español\nfuncion soma(a: Entero) -> Entero { retorna a }\n");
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
    fn range_is_not_parsed_as_float() {
        let r = lexar("1..=5");
        assert!(r.diagnosticos.is_empty());
        assert_eq!(r.tokens[0].kind, TokenKind::Inteiro(1));
        assert_eq!(r.tokens[1].kind, TokenKind::PontoPontoIgual);
        assert_eq!(r.tokens[2].kind, TokenKind::Inteiro(5));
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
                assert!(matches!(&partes[1], ParteTextoLex::Ident { nome, .. } if nome == "nome"));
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
