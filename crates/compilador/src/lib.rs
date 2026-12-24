//! Core pure compiler crate for the Português programming language.
//! Zero I/O and zero subprocess execution happen inside this crate.
//! Núcleo puro do compilador da linguagem Português (sem I/O nem execução externa).

pub mod ast;
pub mod comandos;
pub mod diagnostico;
pub mod gerador_js;
pub mod idioma;
pub mod lexico;
pub mod mapa_fonte;
pub mod semantica;
pub mod sintaxe;
pub mod traducao;

pub use diagnostico::Diagnostico;
pub use gerador_js::{CodigoGerado, Destino, Opcoes};
pub use idioma::Idioma;
pub use traducao::{interno, traduzir};

/// Result of a successful compilation.
#[derive(Debug, Clone)]
pub struct SaidaCompilacao {
    /// Language of the source file.
    pub idioma: Idioma,
    /// JavaScript and source map.
    pub codigo: CodigoGerado,
    /// Warnings.
    pub avisos: Vec<Diagnostico>,
}

type Analise = (
    Idioma,
    ast::Programa,
    semantica::ResultadoSemantica,
    Vec<Diagnostico>,
);

/// Runs the checks in order. Each stage starts only when the previous one has no
/// errors, so one mistake never causes a chain of false messages.
fn analisar(fonte: &str) -> Result<Analise, (Idioma, Vec<Diagnostico>)> {
    let lex = lexico::lexar(fonte);
    let idioma = lex.idioma;
    let mut diags = lex.diagnosticos.clone();
    let tem_erro = |d: &[Diagnostico]| d.iter().any(Diagnostico::eh_erro);
    if tem_erro(&diags) {
        return Err((idioma, diags));
    }
    let sin = sintaxe::analisar(&lex, fonte);
    diags.extend(sin.diagnosticos);
    if tem_erro(&diags) {
        return Err((idioma, diags));
    }
    let mut sem = semantica::verificar(&sin.programa);
    diags.append(&mut sem.diagnosticos);
    if tem_erro(&diags) {
        return Err((idioma, diags));
    }
    Ok((idioma, sin.programa, sem, diags))
}

/// Compiles a `.ptg` source to JavaScript, without reading or writing files.
pub fn compilar(
    fonte: &str,
    opcoes: &Opcoes,
) -> Result<SaidaCompilacao, (Idioma, Vec<Diagnostico>)> {
    let (idioma, programa, sem, avisos) = analisar(fonte)?;
    Ok(SaidaCompilacao {
        idioma,
        codigo: gerador_js::gerar_js(&programa, &sem, opcoes),
        avisos,
    })
}

/// Checks a `.ptg` source and returns its language and diagnostics.
pub fn verificar(fonte: &str) -> (Idioma, Vec<Diagnostico>) {
    match analisar(fonte) {
        Ok((idioma, _, _, avisos)) => (idioma, avisos),
        Err(erro) => erro,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn js(fonte: &str) -> String {
        let op = Opcoes {
            arquivo: "p.ptg",
            fonte: "../fontes/p.ptg",
            arquivo_js: "p.mjs",
            runtime: "./runtime/terminal.mjs",
            destino: Destino::Programa,
        };
        let a = compilar(fonte, &op).expect("compiles").codigo;
        assert_eq!(a, compilar(fonte, &op).expect("compiles").codigo);
        a.codigo_js
    }

    #[test]
    fn same_program_in_three_languages_gives_the_same_code() {
        let limpo = |s: &str| -> String {
            js(s)
                .lines()
                .filter(|l| !l.trim_start().starts_with("//") && !l.starts_with("const $"))
                .map(|l| l.replace("main", "principal") + "\n")
                .collect()
        };
        let pt = "idioma português\nfunção principal()\n    constante nome = leia(\"Nome?\")\n    escreva(\"Olá, {nome}!\")\n    para n em 1 até 5\n        se n == 2 ou não falso\n            continue\n        escreva(n)\n";
        let en = traduzir(pt, Idioma::En).expect("en");
        let es = traduzir(pt, Idioma::Es).expect("es");
        assert_eq!(limpo(pt), limpo(&en));
        assert_eq!(limpo(pt), limpo(&es));
    }

    #[test]
    fn every_word_exists_in_the_three_languages() {
        for idioma in [Idioma::Pt, Idioma::En, Idioma::Es] {
            for p in idioma::PalavraChave::TODAS {
                assert_eq!(
                    idioma::PalavraChave::buscar(idioma, p.grafia(idioma)),
                    Some(p)
                );
            }
            for n in idioma::FuncaoNativa::TODAS {
                assert_eq!(
                    idioma::FuncaoNativa::buscar(idioma, n.grafia(idioma)),
                    Some(n)
                );
            }
        }
    }

    #[test]
    fn names_never_clash_in_javascript() {
        let saida = js("constante class = 1\nvariável x = class\nse x > 0\n    variável x = x + 1\n    escreva(x)\n");
        assert!(saida.contains("const class$ = 1;"));
        assert!(saida.contains("let x$2 = $.soma(x, 1, 4);"));
    }

    #[test]
    fn a_comment_can_never_become_code() {
        let saida = js("escreva(1) // \u{2028}alert(1)\n");
        assert!(!saida.contains('\u{2028}'));
    }

    #[test]
    fn deterministic_fuzz_inputs_never_panics() {
        let alfabeto = [
            "função ",
            "idioma ",
            "português",
            "english",
            "constante ",
            "variável ",
            "se ",
            "senão ",
            "para ",
            "repita ",
            "vezes",
            "leia ",
            "número ",
            "escreva ",
            "em ",
            "até ",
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
            "\n    ",
            "\n        ",
            "\"",
            "\\",
            "1",
            "9999999999999999",
            "..",
            "+",
            "-",
            " -",
            "*",
            "/",
            "%",
            "=",
            "==",
            "!=",
            "<=",
            "->",
            "nome",
            "nome(",
            "me\u{0301}dia",
            "d\u{0430}ta",
            "/* ",
            "*/",
            "//",
            "\u{2028}",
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

        for _ in 0..5_000 {
            let len = prox() % 40;
            let mut s = String::new();
            for _ in 0..len {
                s.push_str(alfabeto[prox() % alfabeto.len()]);
            }
            let _ = verificar(&s);
        }
    }
}
