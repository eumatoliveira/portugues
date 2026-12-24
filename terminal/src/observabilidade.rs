//! Lightweight structured stderr logging for `--verboso` / `PTG_LOG=debug`.
//! Log estruturado leve no stderr ativado por `--verboso` ou `PTG_LOG=debug`.

use std::env;

/// Simple verbosity flag passed through CLI commands.
#[derive(Debug, Clone, Copy, Default)]
pub struct ObservadorLog {
    ativo: bool,
}

impl ObservadorLog {
    /// Creates a logger enabled if `--verboso` was passed or `PTG_LOG=debug`.
    pub fn novo(verboso: bool) -> Self {
        let env_debug = env::var("PTG_LOG")
            .map(|v| v.eq_ignore_ascii_case("debug") || v.eq_ignore_ascii_case("trace"))
            .unwrap_or(false);
        Self {
            ativo: verboso || env_debug,
        }
    }

    /// Emits a structured key=value log line on stderr when enabled.
    pub fn registrar(&self, fase: &str, detalhe: &str) {
        if self.ativo {
            eprintln!("[ptg] fase={fase} {detalhe}");
        }
    }
}
