//! Golden integration test harness running compiled `.mjs` files through Node.js.
//! Harness de testes golden que executa os `.mjs` gerados via Node.js.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use compilador::{compilar, Destino};

fn raiz_repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

#[test]
fn golden_cases_match_expected_output_and_error_codes() {
    let casos_dir = raiz_repo().join("testes").join("casos");
    let temp_base = std::env::temp_dir().join("ptg_golden_tests");
    let _ = fs::remove_dir_all(&temp_base);
    fs::create_dir_all(&temp_base).expect("create temp dir");

    let mut executados = 0usize;
    for entry in fs::read_dir(&casos_dir).expect("read casos dir") {
        let path = entry.expect("dir entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("ptg") {
            continue;
        }
        let stem = path
            .file_stem()
            .expect("stem")
            .to_string_lossy()
            .to_string();
        let src = fs::read_to_string(&path).expect("read ptg");
        let esperado_saida = casos_dir.join(format!("{stem}.saida"));
        let esperado_erro = casos_dir.join(format!("{stem}.erro"));

        if esperado_saida.exists() {
            let out = compilar(
                &src,
                &format!("{stem}.ptg"),
                &format!("{stem}.mjs"),
                Destino::Backend,
            )
            .expect("expected golden case to compile");

            let dir = temp_base.join(&stem);
            fs::create_dir_all(&dir).expect("mkdir");
            let mjs = dir.join(format!("{stem}.mjs"));
            fs::write(&mjs, &out.artefatos.codigo_js).expect("write mjs");
            fs::write(dir.join("ptg_runtime.mjs"), &out.artefatos.runtime_js)
                .expect("write runtime");

            let output = Command::new("node")
                .arg(&mjs)
                .output()
                .expect("node must be installed to run golden tests");
            assert!(
                output.status.success(),
                "node failed for {stem}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            let actual = String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n");
            let expected = fs::read_to_string(&esperado_saida)
                .expect("read expected")
                .replace("\r\n", "\n");
            assert_eq!(actual, expected, "stdout mismatch for {stem}");
            executados += 1;
        } else if esperado_erro.exists() {
            let (_, diags) = compilar(
                &src,
                &format!("{stem}.ptg"),
                &format!("{stem}.mjs"),
                Destino::Backend,
            )
            .expect_err("expected golden error case to fail");
            let codigo_esp = fs::read_to_string(&esperado_erro)
                .expect("read expected error")
                .trim()
                .to_owned();
            assert!(
                diags.iter().any(|d| d.codigo == codigo_esp),
                "expected {codigo_esp} in {diags:?}"
            );
            executados += 1;
        }
    }

    assert!(executados >= 3, "expected at least 3 golden cases");
    let _ = fs::remove_dir_all(&temp_base);
}
