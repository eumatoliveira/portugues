//! Runs the `ptg` program on each file of `casos/`, like a person would.
//! Executa o programa `ptg` em cada arquivo de `casos/`, como uma pessoa faria.
//!
//! `.saida`: expected output. `.erro`: code of a build error. `.falha`: code and
//! line of an error while running. `.entrada`: what is typed.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

fn casos() -> Vec<PathBuf> {
    let pasta = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/casos");
    let mut lista: Vec<PathBuf> = fs::read_dir(pasta)
        .expect("cases")
        .map(|e| e.expect("entry").path())
        .filter(|p| p.extension().is_some_and(|e| e == "ptg"))
        .collect();
    lista.sort();
    assert!(!lista.is_empty());
    lista
}

fn pasta_nova(nome: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("ptg-{}-{nome}", std::process::id()));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).expect("folder");
    p
}

fn ptg(args: &[&str], pasta: &Path, entrada: &str) -> Output {
    let mut filho = Command::new(env!("CARGO_BIN_EXE_ptg"))
        .args(args)
        .current_dir(pasta)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("ptg");
    let mut canal = filho.stdin.take().expect("stdin");
    let _ = canal.write_all(entrada.as_bytes());
    drop(canal);
    filho.wait_with_output().expect("result")
}

fn texto(b: &[u8]) -> String {
    String::from_utf8_lossy(b).replace("\r\n", "\n")
}

/// Some words are shown in the language of the file.
fn em_ingles(s: &str) -> String {
    [
        ("verdadeiro", "true"),
        ("verdadero", "true"),
        ("modelo treinado com", "model trained with"),
        ("modelo entrenado con", "model trained with"),
        (" linhas", " rows"),
        (" filas", " rows"),
    ]
    .iter()
    .fold(s.to_owned(), |t, (de, para)| t.replace(de, para))
}

fn esperado(caso: &Path, tipo: &str) -> Option<String> {
    fs::read_to_string(caso.with_extension(tipo))
        .ok()
        .map(|s| s.replace("\r\n", "\n"))
}

#[test]
fn every_case_gives_the_expected_result() {
    for caso in casos() {
        let nome = caso.file_stem().expect("name").to_string_lossy();
        let pasta = pasta_nova(&nome);
        fs::copy(&caso, pasta.join("caso.ptg")).expect("copy");
        let entrada = esperado(&caso, "entrada").unwrap_or_default();
        let r = ptg(&["executar", "caso.ptg"], &pasta, &entrada);
        let (saida, erros) = (texto(&r.stdout), texto(&r.stderr));
        if let Some(e) = esperado(&caso, "saida") {
            assert_eq!(saida, e, "{nome}\n{erros}");
            assert_eq!(r.status.code(), Some(0), "{nome}\n{erros}");
        } else if let Some(e) = esperado(&caso, "erro") {
            assert!(erros.contains(e.trim()), "{nome}\n{erros}");
            assert_eq!(r.status.code(), Some(1), "{nome}\n{erros}");
        } else {
            let e = esperado(&caso, "falha").expect("expected result");
            let mut partes = e.split_whitespace();
            assert!(
                erros.contains(partes.next().expect("code")),
                "{nome}\n{erros}"
            );
            if let Some(linha) = partes.next() {
                assert!(
                    erros.contains(&format!("caso.ptg:{linha}")),
                    "{nome}\n{erros}"
                );
            }
            assert_eq!(r.status.code(), Some(3), "{nome}\n{erros}");
        }
        fs::remove_dir_all(pasta).expect("clean");
    }
}

#[test]
fn translated_programs_behave_the_same() {
    for caso in casos() {
        let Some(e) = esperado(&caso, "saida") else {
            continue;
        };
        for idioma in ["pt", "en", "es"] {
            let nome = caso.file_stem().expect("name").to_string_lossy();
            let pasta = pasta_nova(&format!("{nome}-{idioma}"));
            fs::copy(&caso, pasta.join("caso.ptg")).expect("copy");
            let t = ptg(
                &["traduzir", "caso.ptg", "--para", idioma, "--escrever"],
                &pasta,
                "",
            );
            assert!(t.status.success(), "{nome} {idioma}\n{}", texto(&t.stderr));
            let entrada = esperado(&caso, "entrada").unwrap_or_default();
            let r = ptg(&["executar", "caso.ptg"], &pasta, &entrada);
            assert_eq!(
                em_ingles(&texto(&r.stdout)),
                em_ingles(&e),
                "{nome} {idioma}\n{}",
                texto(&r.stderr)
            );
            fs::remove_dir_all(pasta).expect("clean");
        }
        // The internal form, in English, is a program that gives the same result.
        let nome = caso.file_stem().expect("name").to_string_lossy();
        let pasta = pasta_nova(&format!("{nome}-interno"));
        fs::copy(&caso, pasta.join("caso.ptg")).expect("copy");
        assert!(ptg(&["compilar", "caso.ptg", "--saida", "s"], &pasta, "")
            .status
            .success());
        let projeto = fs::read_dir(pasta.join("s"))
            .expect("output")
            .map(|e| e.expect("entry").path())
            .find(|p| p.join("interno").is_dir())
            .expect("internal form");
        fs::copy(projeto.join("interno/caso.ptg"), pasta.join("caso.ptg")).expect("copy");
        let entrada = esperado(&caso, "entrada").unwrap_or_default();
        let r = ptg(&["executar", "caso.ptg"], &pasta, &entrada);
        assert_eq!(
            em_ingles(&texto(&r.stdout)),
            em_ingles(&e),
            "{nome}\n{}",
            texto(&r.stderr)
        );
        fs::remove_dir_all(pasta).expect("clean");
    }
}

#[test]
fn ai_reads_tables_and_talks_to_a_model() {
    let r = Command::new("node")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/ia.mjs"))
        .arg(env!("CARGO_BIN_EXE_ptg"))
        .output()
        .expect("node");
    assert!(r.status.success(), "{}", texto(&r.stderr));
}

#[test]
fn data_is_cleaned_measured_and_shared_with_python_and_r() {
    let r = Command::new("node")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/dados.mjs"))
        .arg(env!("CARGO_BIN_EXE_ptg"))
        .output()
        .expect("node");
    print!("{}", texto(&r.stdout));
    assert!(r.status.success(), "{}", texto(&r.stderr));
}

#[test]
fn output_follows_the_project() {
    let base = pasta_nova("projeto");
    for idioma in ["pt", "en", "es"] {
        let r = ptg(&["novo", idioma, "--idioma", idioma], &base, "");
        assert!(r.status.success(), "{}", texto(&r.stderr));
        let r = ptg(&["compilar", idioma], &base, "");
        assert!(r.status.success(), "{idioma}\n{}", texto(&r.stderr));
    }
    let p = base.join("pt");
    let out = p.join("output/pt");
    for f in [
        "README.md",
        "package.json",
        "Dockerfile",
        "compose.yaml",
        "public/contador.html",
        "public/index.html",
        "src/api/contas.mjs",
        "src/programas/ola.mjs",
        "src/servidor.mjs",
        "fontes/ola.ptg",
        "interno/ola.ptg",
        "src/runtime/ia.mjs",
        "src/runtime/ia-servicos.mjs",
        "public/runtime/ia.mjs",
        "src/runtime/dados.mjs",
        "src/runtime/pontes.mjs",
        "src/runtime/ponte.py",
        "src/runtime/ponte.R",
        "public/runtime/dados.mjs",
    ] {
        assert!(out.join(f).is_file(), "{f}");
    }

    // A file created by the person is never touched.
    fs::write(out.join("src/programas/meu.mjs"), "1").expect("write");
    fs::write(out.join("package.json"), "{\"type\":\"module\"}").expect("write");
    // An error keeps the last version that worked.
    let antes = fs::read_to_string(out.join("src/api/contas.mjs")).expect("read");
    fs::write(p.join("contas.api.ptg"), "função {").expect("write");
    fs::remove_file(p.join("ola.ptg")).expect("remove");
    let r = ptg(&["compilar", "pt", "--formato", "json"], &base, "");
    assert_eq!(r.status.code(), Some(1));
    assert!(texto(&r.stdout).starts_with("[{"));
    assert_eq!(
        fs::read_to_string(out.join("src/api/contas.mjs")).expect("read"),
        antes
    );
    assert!(!out.join("src/programas/ola.mjs").exists());
    assert!(out.join("src/programas/meu.mjs").exists());
    assert_eq!(
        fs::read_to_string(out.join("package.json")).expect("read"),
        "{\"type\":\"module\"}"
    );

    let r = ptg(&["compilar", "pt", "--inexistente"], &base, "");
    assert_eq!(r.status.code(), Some(2));
    fs::remove_dir_all(base).expect("clean");
}

#[test]
fn generated_server_answers_pages_api_webhooks_and_ai_tools() {
    let base = pasta_nova("servidor");
    assert!(ptg(&["novo", "loja"], &base, "").status.success());
    let p = base.join("loja");
    fs::write(
        p.join("avisos.webhook.ptg"),
        "função chegou(pedido)\n    constante total = busque(\"total\" 0) + 1\n    guarde(\"total\" total)\n    retorne total\n",
    )
    .expect("write");
    fs::write(
        p.join("ajuda.mcp.ptg"),
        "// Cumprimenta alguém.\nfunção saudação(nome)\n    escreva(\"isto vai para os registros\")\n    retorne \"Olá, {nome}!\"\n",
    )
    .expect("write");
    let r = ptg(&["compilar", "loja"], &base, "");
    assert!(r.status.success(), "{}", texto(&r.stderr));
    let r = Command::new("node")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/servidor.mjs"))
        .arg(p.join("output/loja"))
        .output()
        .expect("node");
    assert!(
        r.status.success(),
        "{}{}",
        texto(&r.stdout),
        texto(&r.stderr)
    );
    fs::remove_dir_all(base).expect("clean");
}

/// The colours of the editor must know every word of the language.
/// As cores do editor precisam conhecer todas as palavras da linguagem.
#[test]
fn the_editor_knows_every_word() {
    use compilador::idioma::{FuncaoNativa, Idioma, PalavraChave};
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let fonte =
        fs::read_to_string(raiz.join("pacotes/vscode/gerar-extensao.cjs")).expect("generator");
    for (idioma, inicio) in [
        (Idioma::Pt, "  pt: {"),
        (Idioma::En, "  en: {"),
        (Idioma::Es, "  es: {"),
    ] {
        let bloco = fonte.split_once(inicio).expect("language").1;
        let bloco = bloco.split_once("\n  },").expect("end").0;
        let palavras = PalavraChave::TODAS.iter().map(|p| p.grafia(idioma));
        let funcoes = FuncaoNativa::TODAS.iter().map(|f| f.grafia(idioma));
        for palavra in palavras.chain(funcoes) {
            assert!(
                bloco.contains(&format!("'{palavra}'")),
                "{palavra} has no colour"
            );
        }
    }
    // The panel has its own editor, with the same words.
    // O painel tem o próprio editor, com as mesmas palavras.
    let painel =
        fs::read_to_string(raiz.join("pacotes/npm/painel/codigo.js")).expect("panel editor");
    for (idioma, inicio) in [
        (Idioma::Pt, "  pt: {"),
        (Idioma::En, "  en: {"),
        (Idioma::Es, "  es: {"),
    ] {
        let bloco = painel.split_once(inicio).expect("language").1;
        let bloco = bloco.split_once("\n  },").expect("end").0;
        let palavras = PalavraChave::TODAS.iter().map(|p| p.grafia(idioma));
        let funcoes = FuncaoNativa::TODAS.iter().map(|f| f.grafia(idioma));
        for palavra in palavras.chain(funcoes) {
            assert!(
                bloco.contains(&format!("\"{palavra}\"")),
                "{palavra} has no colour in the panel"
            );
        }
    }
}

/// The examples of the documentation must work.
/// Os exemplos da documentação precisam funcionar.
#[test]
fn documentation_examples_compile() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let mut exemplos = vec![];
    for pasta in ["exemplos", "exemplos/loja", "exemplos/ia"] {
        for e in fs::read_dir(docs.join(pasta)).expect("examples") {
            let p = e.expect("entry").path();
            if p.extension().is_some_and(|e| e == "ptg") {
                exemplos.push(fs::read_to_string(&p).expect("example"));
            }
        }
    }
    let guia = fs::read_to_string(docs.join("guia.md"))
        .expect("guide")
        .replace("\r\n", "\n");
    // As partes do guia usam nomes criados nas partes anteriores.
    for bloco in guia.split("```text\n").skip(1) {
        let codigo = bloco.split("```").next().unwrap_or_default();
        exemplos.push(format!("pontos = 0\nidade = 1\n{codigo}"));
    }
    assert!(exemplos.len() > 10);
    for fonte in exemplos {
        let (_, erros) = compilador::verificar(&fonte);
        assert!(erros.is_empty(), "{erros:?}\n{fonte}");
    }
}
