//! Structured diagnostics compatible with plain-text output and LSP-style JSON.
//! Diagnósticos estruturados compatíveis com saída em texto e JSON (estilo LSP).

use crate::idioma::Idioma;

/// 1-based source position in Unicode scalar values (characters).
/// Posição 1-based em caracteres Unicode no arquivo fonte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Posicao {
    /// 1-based line number.
    pub linha: usize,
    /// 1-based column number (in characters).
    pub coluna: usize,
    /// 0-based UTF-8 byte offset in the source string.
    pub byte: usize,
}

impl Posicao {
    /// Returns the position that comes later in the file.
    pub(crate) fn max_por_byte(self, outra: Self) -> Self {
        if outra.byte > self.byte {
            outra
        } else {
            self
        }
    }
}

/// Half-open source span `[inicio, fim)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Faixa {
    /// Inclusive start position.
    pub inicio: Posicao,
    /// Exclusive end position.
    pub fim: Posicao,
}

impl Faixa {
    /// Builds a span from start and end positions.
    pub fn nova(inicio: Posicao, fim: Posicao) -> Self {
        Self { inicio, fim }
    }
}

/// Diagnostic severity aligned with LSP `DiagnosticSeverity` values (1..=4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severidade {
    /// Blocking error (`Error = 1`).
    Erro = 1,
    /// Non-blocking warning (`Warning = 2`).
    Aviso = 2,
    /// Informational message (`Information = 3`).
    Info = 3,
    /// Suggestion/hint (`Hint = 4`).
    Dica = 4,
}

impl Severidade {
    /// Label localized to `idioma`.
    pub fn rotulo(self, idioma: Idioma) -> &'static str {
        match (self, idioma) {
            (Severidade::Erro, Idioma::Pt | Idioma::Es) => "ERRO",
            (Severidade::Erro, Idioma::En) => "ERROR",
            (Severidade::Aviso, Idioma::Pt | Idioma::Es) => "AVISO",
            (Severidade::Aviso, Idioma::En) => "WARNING",
            (Severidade::Info, _) => "INFO",
            (Severidade::Dica, Idioma::Pt) => "DICA",
            (Severidade::Dica, Idioma::En) => "HINT",
            (Severidade::Dica, Idioma::Es) => "CONSEJO",
        }
    }
}

/// Single compiler diagnostic (`PTG-XXXX`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostico {
    /// Stable catalog code (e.g. `PTG-0201`).
    pub codigo: &'static str,
    /// Severity level (matches LSP numeric codes).
    pub severidade: Severidade,
    /// Source span where the issue occurred.
    pub faixa: Faixa,
    /// Short title (shown on the header line).
    pub titulo: String,
    /// Plain-language explanation (at most 3 short sentences).
    pub mensagem: String,
    /// Optional expected value/type label.
    pub esperado: Option<String>,
    /// Optional received value/type label.
    pub recebido: Option<String>,
    /// Optional actionable fix suggestion.
    pub sugestao: Option<String>,
}

impl Diagnostico {
    /// Creates an error diagnostic without optional fields.
    pub fn erro(
        codigo: &'static str,
        faixa: Faixa,
        titulo: impl Into<String>,
        mensagem: impl Into<String>,
    ) -> Self {
        Self {
            codigo,
            severidade: Severidade::Erro,
            faixa,
            titulo: titulo.into(),
            mensagem: mensagem.into(),
            esperado: None,
            recebido: None,
            sugestao: None,
        }
    }

    /// Creates a warning diagnostic without optional fields.
    pub fn aviso(
        codigo: &'static str,
        faixa: Faixa,
        titulo: impl Into<String>,
        mensagem: impl Into<String>,
    ) -> Self {
        Self {
            codigo,
            severidade: Severidade::Aviso,
            faixa,
            titulo: titulo.into(),
            mensagem: mensagem.into(),
            esperado: None,
            recebido: None,
            sugestao: None,
        }
    }

    /// Attaches expected and received descriptions.
    pub fn com_tipos(mut self, esperado: impl Into<String>, recebido: impl Into<String>) -> Self {
        self.esperado = Some(esperado.into());
        self.recebido = Some(recebido.into());
        self
    }

    /// Attaches a suggested fix.
    pub fn com_sugestao(mut self, sugestao: impl Into<String>) -> Self {
        self.sugestao = Some(sugestao.into());
        self
    }

    /// Returns `true` when this diagnostic is a blocking error.
    pub fn eh_erro(&self) -> bool {
        self.severidade == Severidade::Erro
    }

    /// Renders a human-friendly, accessible diagnostic block.
    /// Renderiza o diagnóstico em texto acessível e claro.
    pub fn formatar_texto(&self, arquivo: &str, fonte: &str, idioma: Idioma) -> String {
        let mut out = String::new();
        out.push_str(&format!(
            "{} {} — {}\n  --> {}:{}:{}\n",
            self.severidade.rotulo(idioma),
            self.codigo,
            self.titulo,
            arquivo,
            self.faixa.inicio.linha.max(1),
            self.faixa.inicio.coluna.max(1),
        ));

        let linhas: Vec<&str> = fonte.lines().collect();
        let idx = self.faixa.inicio.linha.saturating_sub(1);
        if let Some(linha_texto) = linhas.get(idx) {
            let num = format!("{}", idx + 1);
            let pad = " ".repeat(num.len());
            let col = self.faixa.inicio.coluna.saturating_sub(1);
            let largura = if self.faixa.fim.linha == self.faixa.inicio.linha
                && self.faixa.fim.coluna > self.faixa.inicio.coluna
            {
                self.faixa.fim.coluna - self.faixa.inicio.coluna
            } else {
                1
            };
            out.push_str(&format!("{pad} |\n{num} | {linha_texto}\n"));
            out.push_str(&format!(
                "{pad} | {}{}\n",
                " ".repeat(col),
                "^".repeat(largura.max(1))
            ));
        }

        out.push_str(&self.mensagem);
        out.push('\n');

        if let (Some(esp), Some(rec)) = (&self.esperado, &self.recebido) {
            let (l_esp, l_rec) = match idioma {
                Idioma::Pt => ("Esperado", "Recebido"),
                Idioma::En => ("Expected", "Received"),
                Idioma::Es => ("Esperado", "Recibido"),
            };
            out.push_str(&format!("{l_esp}: {esp}\n{l_rec}: {rec}\n"));
        }

        if let Some(sug) = &self.sugestao {
            let l_sug = match idioma {
                Idioma::Pt => "Correção sugerida",
                Idioma::En => "Suggested fix",
                Idioma::Es => "Corrección sugerida",
            };
            out.push_str(&format!("{l_sug}: {sug}\n"));
        }
        out
    }

    /// Renders this diagnostic as a compact LSP-compatible JSON object.
    /// Note: LSP positions are 0-based, whereas display positions are 1-based.
    pub fn formatar_json(&self, arquivo: &str) -> String {
        let start_line = self.faixa.inicio.linha.saturating_sub(1);
        let start_char = self.faixa.inicio.coluna.saturating_sub(1);
        let end_line = self
            .faixa
            .fim
            .linha
            .max(self.faixa.inicio.linha)
            .saturating_sub(1);
        let end_char = if self.faixa.fim.linha == self.faixa.inicio.linha
            && self.faixa.fim.coluna > self.faixa.inicio.coluna
        {
            self.faixa.fim.coluna.saturating_sub(1)
        } else {
            start_char + 1
        };

        let mut msg = self.mensagem.clone();
        if let Some(sug) = &self.sugestao {
            msg.push_str(" | ");
            msg.push_str(sug);
        }

        format!(
            "{{\"file\":{},\"range\":{{\"start\":{{\"line\":{},\"character\":{}}},\"end\":{{\"line\":{},\"character\":{}}}}},\"severity\":{},\"code\":{},\"source\":\"ptg\",\"message\":{}}}",
            escapar_json(arquivo),
            start_line,
            start_char,
            end_line,
            end_char,
            self.severidade as u8,
            escapar_json(self.codigo),
            escapar_json(&msg),
        )
    }
}

/// Renders a list of diagnostics as a JSON array.
pub fn formatar_lista_json(arquivo: &str, diags: &[Diagnostico]) -> String {
    let itens: Vec<String> = diags.iter().map(|d| d.formatar_json(arquivo)).collect();
    format!("[{}]", itens.join(","))
}

/// Escapes a string safely for JSON output without external dependencies.
pub fn escapar_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Helper picking localized text for PT/EN/ES.
pub fn texto_local(
    idioma: Idioma,
    pt: &'static str,
    en: &'static str,
    es: &'static str,
) -> &'static str {
    match idioma {
        Idioma::Pt => pt,
        Idioma::En => en,
        Idioma::Es => es,
    }
}
