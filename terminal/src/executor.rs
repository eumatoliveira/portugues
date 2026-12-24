//! Runtime execution adapter isolating Node.js subprocess calls.
//! Adapter de execução que isola chamadas de processo ao Node.js.

use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;

/// Execution error surfaced with catalog code `PTG-0901` / `PTG-0902`.
#[derive(Debug, Clone)]
pub struct ErroExecucao {
    /// Stable diagnostic code.
    pub codigo: &'static str,
    /// Human-friendly explanation.
    pub mensagem: String,
    /// Actionable fix hint.
    pub sugestao: String,
}

/// Port/Adapter trait for running generated `.mjs` files.
pub trait Executor {
    /// Executes a generated ES module file and returns its exit code.
    fn executar_mjs(&self, caminho_mjs: &Path) -> Result<i32, ErroExecucao>;
}

/// Default adapter executing generated `.mjs` via the local `node` binary.
#[derive(Debug, Default)]
pub struct ExecutorNode;

impl Executor for ExecutorNode {
    fn executar_mjs(&self, caminho_mjs: &Path) -> Result<i32, ErroExecucao> {
        let status = Command::new("node").arg(caminho_mjs).status();
        match status {
            Ok(s) => Ok(s.code().unwrap_or(3)),
            Err(e) if e.kind() == ErrorKind::NotFound => Err(ErroExecucao {
                codigo: "PTG-0901",
                mensagem: "Node.js não foi encontrado no PATH para executar o código gerado."
                    .to_owned(),
                sugestao: "Instale Node.js LTS manualmente (https://nodejs.org/) e tente novamente. O `ptg` nunca instala programas sem sua confirmação."
                    .to_owned(),
            }),
            Err(e) => Err(ErroExecucao {
                codigo: "PTG-0902",
                mensagem: format!("Falha ao iniciar o Node.js: {e}"),
                sugestao: "Verifique permissões de execução e tente novamente.".to_owned(),
            }),
        }
    }
}
