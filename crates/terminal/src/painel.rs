//! Shortcuts written in `output/` to open the control panel.
//! Atalhos gravados em `output/` para abrir o painel de controle.

use std::env;
use std::fs;
use std::io;
use std::path::Path;

/// Writes `painel.html` and the launcher of this system next to the generated projects.
pub fn gravar_atalhos(output: &Path) -> io::Result<()> {
    gravar(
        &output.join("painel.html"),
        include_str!("modelos/painel.html"),
    )?;
    // Inside WSL the person still uses Windows.
    if cfg!(windows) || env::var_os("PTG_NODE_WINDOWS").is_some() {
        let texto = include_str!("modelos/abrir-painel.cmd")
            .replace("\r\n", "\n")
            .replace('\n', "\r\n");
        return gravar(&output.join("Abrir painel.cmd"), &texto);
    }
    // macOS opens `.command` files with two clicks.
    let nome = if cfg!(target_os = "macos") {
        "Abrir painel.command"
    } else {
        "Abrir painel.sh"
    };
    let destino = output.join(nome);
    let texto = include_str!("modelos/abrir-painel.sh").replace("\r\n", "\n");
    gravar(&destino, &texto)?;
    permitir_abrir(&destino)
}

fn gravar(destino: &Path, texto: &str) -> io::Result<()> {
    if fs::read_to_string(destino).is_ok_and(|a| a == texto) {
        return Ok(());
    }
    fs::write(destino, texto)
}

#[cfg(unix)]
fn permitir_abrir(destino: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(destino, fs::Permissions::from_mode(0o755))
}

#[cfg(not(unix))]
fn permitir_abrir(_: &Path) -> io::Result<()> {
    Ok(())
}
