//! Shortcuts written in `output/` to open the control panel.
//! Atalhos gravados em `output/` para abrir o painel de controle.

use std::fs;
use std::io;
use std::path::Path;

/// Writes `painel.html` and the launcher next to the generated projects.
pub fn gravar_atalhos(output: &Path) -> io::Result<()> {
    for (nome, texto) in [
        (
            "painel.html",
            include_str!("modelos/painel.html").to_owned(),
        ),
        (
            "Abrir painel.cmd",
            include_str!("modelos/abrir-painel.cmd")
                .replace("\r\n", "\n")
                .replace('\n', "\r\n"),
        ),
    ] {
        let destino = output.join(nome);
        if !fs::read_to_string(&destino).is_ok_and(|a| a == texto) {
            fs::write(destino, texto)?;
        }
    }
    Ok(())
}
