//! Core pure compiler crate for the Português programming language.
//! Zero I/O and zero subprocess execution happen inside this crate.
//! Núcleo puro do compilador da linguagem Português (sem I/O nem execução externa).

pub mod ast;
pub mod diagnostico;
pub mod gerador_js;
pub mod idioma;
pub mod lexico;
pub mod mapa_fonte;
pub mod semantica;
pub mod sintaxe;
pub mod traducao;

pub use diagnostico::Diagnostico;
pub use gerador_js::{CodigoGerado, Destino};
pub use idioma::Idioma;
pub use traducao::traduzir;

/// Compilation metrics emitted for observability (`--verboso` / `PTG_LOG=debug`).
#[derive(Debug, Clone, Default)]
pub struct MetricasCompilacao {
    /// Active source language detected from the file.
    pub idioma: Idioma,
    /// Number of tokens produced by the lexer.
    pub tokens: usize,
    /// Number of top-level AST items.
    pub itens: usize,
    /// Number of diagnostics (errors + warnings).
    pub diagnosticos: usize,
}

/// Successful output from compiling a single `.ptg` file.
#[derive(Debug, Clone)]
pub struct SaidaCompilacao {
    /// Active source language.
    pub idioma: Idioma,
    /// Generated JS, source map, runtime, and optional HTML.
    pub artefatos: CodigoGerado,
    /// Non-blocking diagnostics (e.g. UTS #39 warnings).
    pub avisos: Vec<Diagnostico>,
    /// Pipeline metrics.
    pub metricas: MetricasCompilacao,
}

/// Compiles a `.ptg` source string to JavaScript ES Module artifacts without I/O.
/// Compila um fonte `.ptg` para artefatos ES Module JavaScript sem I/O.
pub fn compilar(
    fonte: &str,
    arquivo_fonte: &str,
    arquivo_js: &str,
    destino: Destino,
) -> Result<SaidaCompilacao, (Idioma, Vec<Diagnostico>)> {
    let lex = lexico::lexar(fonte);
    let mut diags = lex.diagnosticos.clone();
    let idioma = lex.idioma;

    let sin = sintaxe::analisar(&lex, fonte);
    diags.extend(sin.diagnosticos);

    let sem = semantica::verificar(&sin.programa);
    diags.extend(sem.diagnosticos.clone());

    let metricas = MetricasCompilacao {
        idioma,
        tokens: lex.tokens.len(),
        itens: sin.programa.itens.len(),
        diagnosticos: diags.len(),
    };

    if diags.iter().any(Diagnostico::eh_erro) {
        return Err((idioma, diags));
    }

    let artefatos = gerador_js::gerar_js(&sin.programa, &sem, arquivo_fonte, arquivo_js, destino);
    Ok(SaidaCompilacao {
        idioma,
        artefatos,
        avisos: diags,
        metricas,
    })
}

/// Checks a `.ptg` source string and returns `(idioma, diagnostics)` without generating files.
/// Verifica um fonte `.ptg` e retorna `(idioma, diagnósticos)` sem gerar código.
pub fn verificar(fonte: &str) -> (Idioma, Vec<Diagnostico>) {
    let lex = lexico::lexar(fonte);
    let mut diags = lex.diagnosticos.clone();
    let sin = sintaxe::analisar(&lex, fonte);
    diags.extend(sin.diagnosticos);
    let sem = semantica::verificar(&sin.programa);
    diags.extend(sem.diagnosticos);
    (lex.idioma, diags)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn official_first_program_compiles_deterministically() {
        let src = "idioma português\nfunção principal() {\n    constante nome = \"Matheus\"\n    escreva(\"Olá, {nome}!\")\n    para número em 1..=5 {\n        escreva(número)\n    }\n    escreva(\"Bem-vindo à linguagem Português!\")\n}\n";
        let a = compilar(src, "ola.ptg", "ola.mjs", Destino::Backend).expect("compile 1");
        let b = compilar(src, "ola.ptg", "ola.mjs", Destino::Backend).expect("compile 2");
        assert_eq!(a.artefatos.codigo_js, b.artefatos.codigo_js);
        assert_eq!(a.artefatos.mapa_fonte, b.artefatos.mapa_fonte);
        assert!(a
            .artefatos
            .codigo_js
            .contains("// ola.ptg:3 │ constante nome = \"Matheus\""));
        assert!(a
            .artefatos
            .codigo_js
            .contains("//# sourceMappingURL=ola.mjs.map"));
    }

    #[test]
    fn translated_pt_en_es_emit_identical_js_without_comments() {
        let strip = |js: &str| -> String {
            js.lines()
                .filter(|l| !l.trim_start().starts_with("//"))
                .collect::<Vec<_>>()
                .join("\n")
        };
        let pt = "idioma português\nfunção principal() {\n    constante nome = \"Matheus\"\n    escreva(\"Olá, {nome}!\")\n    para numero em 1..=5 {\n        escreva(numero)\n    }\n}\n";
        let en = traduzir(pt, Idioma::En).expect("en");
        let es = traduzir(pt, Idioma::Es).expect("es");

        let js_pt = compilar(pt, "p.ptg", "p.mjs", Destino::Backend)
            .expect("pt")
            .artefatos
            .codigo_js;
        let js_en = compilar(&en, "p.ptg", "p.mjs", Destino::Backend)
            .expect("en")
            .artefatos
            .codigo_js;
        let js_es = compilar(&es, "p.ptg", "p.mjs", Destino::Backend)
            .expect("es")
            .artefatos
            .codigo_js;

        assert_eq!(strip(&js_pt), strip(&js_en));
        assert_eq!(strip(&js_pt), strip(&js_es));
    }

    #[test]
    fn js_reserved_word_identifier_is_escaped_safely() {
        let src = "constante class = 1\nescreva(class)\n";
        let out = compilar(src, "r.ptg", "r.mjs", Destino::Backend).expect("compile");
        assert!(out.artefatos.codigo_js.contains("const class$ = 1;"));
        assert!(out.artefatos.codigo_js.contains("__ptg_escreva(class$);"));
    }

    #[test]
    fn web_target_emits_accessible_html() {
        let src = "escreva(\"Oi web!\")\n";
        let out = compilar(src, "loja.web.ptg", "loja.web.mjs", Destino::Web).expect("web");
        let html = out.artefatos.html.expect("html present");
        assert!(html.contains("role=\"log\""));
        assert!(html.contains("aria-live=\"polite\""));
        assert!(out.artefatos.runtime_js.contains("textContent"));
        assert!(!out.artefatos.runtime_js.contains("innerHTML"));
    }

    #[test]
    fn deterministic_fuzz_1k_inputs_never_panics() {
        let alfabeto = [
            "função ",
            "funcao ",
            "function ",
            "idioma ",
            "português",
            "english",
            "español",
            "constante ",
            "variável ",
            "se ",
            "senão ",
            "para ",
            "em ",
            "enquanto ",
            "retorne ",
            "pare",
            "continue",
            "{",
            "}",
            "(",
            ")",
            "[",
            "]",
            ",",
            ":",
            ";",
            "\n",
            "\"",
            "\\",
            "1",
            "999999999999999999",
            "..=",
            "..",
            "+",
            "-",
            "*",
            "/",
            "%",
            "==",
            "!=",
            "<=",
            "->",
            "nome",
            "m\u{00e9}dia",
            "me\u{0301}dia",
            "d\u{0430}ta",
            "/* ",
            "*/",
            "//",
            " ",
        ];
        // Simple deterministic xorshift64 PRNG (zero deps).
        let mut estado: u64 = 0x5EED_CAFE_BABE_1234;
        let mut prox = || -> usize {
            estado ^= estado << 13;
            estado ^= estado >> 7;
            estado ^= estado << 17;
            estado as usize
        };

        for _ in 0..1_000 {
            let len = prox() % 24;
            let mut s = String::new();
            for _ in 0..len {
                s.push_str(alfabeto[prox() % alfabeto.len()]);
            }
            let _ = compilar(&s, "fuzz.ptg", "fuzz.mjs", Destino::Backend);
        }
    }
}
