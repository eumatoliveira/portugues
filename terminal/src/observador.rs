//! File-watching adapter that recompiles only modified `.ptg` files.
//! Adapter de observação que recompila apenas os arquivos `.ptg` modificados.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, SystemTime};

use crate::projeto;

/// Adapter trait abstracting filesystem operations for testable watching.
pub trait SistemaArquivos {
    /// Lists `.ptg` files inside `dir`.
    fn listar_ptg(&self, dir: &Path) -> io::Result<Vec<PathBuf>>;
    /// Reads modification timestamp for a file.
    fn modificado_em(&self, arquivo: &Path) -> io::Result<SystemTime>;
}

/// Adapter trait abstracting sleep so watcher loops stay deterministic in tests.
pub trait Relogio {
    /// Sleeps for `ms` milliseconds.
    fn dormir(&self, ms: u64);
}

/// Real OS filesystem adapter.
#[derive(Debug, Default)]
pub struct FsReal;

impl SistemaArquivos for FsReal {
    fn listar_ptg(&self, dir: &Path) -> io::Result<Vec<PathBuf>> {
        projeto::listar_arquivos_ptg(dir)
    }

    fn modificado_em(&self, arquivo: &Path) -> io::Result<SystemTime> {
        fs::metadata(arquivo)?.modified()
    }
}

/// Real wall-clock sleep adapter.
#[derive(Debug, Default)]
pub struct RelogioReal;

impl Relogio for RelogioReal {
    fn dormir(&self, ms: u64) {
        thread::sleep(Duration::from_millis(ms));
    }
}

/// Computes which `.ptg` files were added or modified since `estado_anterior`,
/// updating `estado_anterior` with the fresh timestamps.
pub fn detectar_alterados(
    fs_adapter: &dyn SistemaArquivos,
    alvo: &Path,
    estado_anterior: &mut BTreeMap<PathBuf, SystemTime>,
) -> io::Result<Vec<PathBuf>> {
    let arquivos = if alvo.is_file() {
        vec![alvo.to_path_buf()]
    } else {
        fs_adapter.listar_ptg(alvo)?
    };

    let mut alterados = Vec::new();
    for arq in arquivos {
        let mtime = match fs_adapter.modificado_em(&arq) {
            Ok(t) => t,
            Err(_) => continue,
        };
        let mudou = match estado_anterior.get(&arq) {
            None => true,
            Some(&anterior) => mtime > anterior,
        };
        if mudou {
            estado_anterior.insert(arq.clone(), mtime);
            alterados.push(arq);
        }
    }
    Ok(alterados)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct FsFalso {
        mtimes: RefCell<BTreeMap<PathBuf, SystemTime>>,
    }

    impl SistemaArquivos for FsFalso {
        fn listar_ptg(&self, _dir: &Path) -> io::Result<Vec<PathBuf>> {
            Ok(self.mtimes.borrow().keys().cloned().collect())
        }
        fn modificado_em(&self, arquivo: &Path) -> io::Result<SystemTime> {
            self.mtimes
                .borrow()
                .get(arquivo)
                .copied()
                .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "missing"))
        }
    }

    #[test]
    fn recompiles_only_modified_destination_file() {
        let t0 = SystemTime::UNIX_EPOCH;
        let t1 = t0 + Duration::from_secs(5);
        let web = PathBuf::from("loja.web.ptg");
        let back = PathBuf::from("api.backend.ptg");

        let mut map = BTreeMap::new();
        map.insert(web.clone(), t0);
        map.insert(back.clone(), t0);
        let fs_falso = FsFalso {
            mtimes: RefCell::new(map),
        };
        let mut estado = BTreeMap::new();

        // First scan picks up both files.
        let inicial =
            detectar_alterados(&fs_falso, Path::new("proj"), &mut estado).expect("scan 1");
        assert_eq!(inicial.len(), 2);

        // No change -> nothing recompiled.
        let vazio = detectar_alterados(&fs_falso, Path::new("proj"), &mut estado).expect("scan 2");
        assert!(vazio.is_empty());

        // Touch only `loja.web.ptg` -> only web target reported.
        fs_falso.mtimes.borrow_mut().insert(web.clone(), t1);
        let mudou = detectar_alterados(&fs_falso, Path::new("proj"), &mut estado).expect("scan 3");
        assert_eq!(mudou, vec![web]);
    }
}
