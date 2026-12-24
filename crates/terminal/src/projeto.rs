//! Finds a project, reads `portugues.toml` and creates new projects.
//! Encontra o projeto, lê o `portugues.toml` e cria projetos novos.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use compilador::idioma::dobrar_acentos;
use compilador::{Destino, Idioma};

/// Settings of `portugues.toml`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Config {
    /// Project name.
    pub nome: Option<String>,
    /// Language of the generated guide.
    pub idioma: Idioma,
    /// Look of the pages: `cor`, `tema`, `fonte`, `tamanho`, `animacoes`.
    pub aparencia: BTreeMap<String, String>,
    /// Targets chosen by hand, by file name.
    pub destinos: BTreeMap<String, Destino>,
}

/// Values accepted in `[aparencia]`. The first one is the default.
const APARENCIA: [(&str, &[&str]); 5] = [
    ("cor", &["azul", "verde", "rosa", "roxo", "laranja"]),
    ("tema", &["auto", "claro", "escuro"]),
    ("fonte", &["sistema", "leitura", "codigo"]),
    ("tamanho", &["normal", "grande"]),
    ("animacoes", &["sim", "nao"]),
];

/// Reads the small part of TOML used by `portugues.toml`.
pub fn ler_config(texto: &str) -> Result<Config, String> {
    let mut cfg = Config::default();
    let mut secao = String::new();
    for (i, bruta) in texto.lines().enumerate() {
        let linha = sem_comentario(bruta).trim();
        if linha.is_empty() {
            continue;
        }
        if let Some(nome) = linha.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            secao = dobrar_acentos(nome.trim()).to_lowercase();
            continue;
        }
        let erro = |msg: String| format!("portugues.toml, linha {}: {msg}", i + 1);
        let Some((chave, valor)) = linha.split_once('=') else {
            return Err(erro("escreva assim: `nome = \"valor\"`.".to_owned()));
        };
        let chave = chave.trim().trim_matches('"');
        let valor = valor
            .trim()
            .trim_matches('"')
            .replace("\\\"", "\"")
            .replace("\\\\", "\\");
        match secao.as_str() {
            "" | "projeto" => match chave {
                "nome" => cfg.nome = Some(valor),
                "idioma" => {
                    cfg.idioma = Idioma::de_codigo(&valor)
                        .ok_or_else(|| erro(format!("`{valor}` não é pt, en ou es.")))?;
                }
                _ => {}
            },
            "aparencia" => {
                let chave = dobrar_acentos(chave).to_lowercase();
                let valor = dobrar_acentos(&valor).to_lowercase();
                if let Some((_, opcoes)) = APARENCIA.iter().find(|(c, _)| *c == chave) {
                    if !opcoes.contains(&valor.as_str()) {
                        return Err(erro(format!("`{chave}` aceita: {}.", opcoes.join(", "))));
                    }
                    cfg.aparencia.insert(chave, valor);
                }
            }
            "destinos" => {
                let destino = Destino::de_texto(&valor).ok_or_else(|| {
                    erro(format!(
                        "`{valor}` não é programa, web, api, webhook ou mcp."
                    ))
                })?;
                cfg.destinos.insert(chave.to_owned(), destino);
            }
            _ => {}
        }
    }
    Ok(cfg)
}

/// Removes a `#` comment, but keeps `#` inside quotes.
fn sem_comentario(linha: &str) -> &str {
    let mut em_aspas = false;
    for (i, c) in linha.char_indices() {
        match c {
            '"' => em_aspas = !em_aspas,
            '#' if !em_aspas => return &linha[..i],
            _ => {}
        }
    }
    linha
}

/// A folder with `.ptg` files.
#[derive(Debug, Clone)]
pub struct Projeto {
    /// Project folder.
    pub raiz: PathBuf,
    /// Settings.
    pub config: Config,
    tem_config: bool,
}

/// Full path. On Windows, Node.js does not open the `\\?\C:\` form, so it is removed.
pub fn completo(caminho: &Path) -> io::Result<PathBuf> {
    let c = fs::canonicalize(caminho)?;
    let curto = c.to_str().and_then(sem_prefixo).map(PathBuf::from);
    Ok(curto.unwrap_or(c))
}

/// `\\?\C:\a` becomes `C:\a`. Network paths and other forms do not change.
fn sem_prefixo(caminho: &str) -> Option<&str> {
    let resto = caminho.strip_prefix(r"\\?\")?;
    (resto.as_bytes().get(1) == Some(&b':')).then_some(resto)
}

impl Projeto {
    /// Opens the project of a file or folder. `portugues.toml` marks the root.
    pub fn abrir(alvo: &Path) -> Result<Self, String> {
        let completo =
            completo(alvo).map_err(|_| format!("Não encontramos `{}`.", alvo.display()))?;
        let pasta = if completo.is_dir() {
            completo.as_path()
        } else {
            completo.parent().unwrap_or(&completo)
        };
        let marcada = pasta
            .ancestors()
            .find(|p| p.join("portugues.toml").is_file());
        let raiz = marcada.unwrap_or(pasta).to_path_buf();
        let config = match marcada {
            Some(p) => ler_config(
                &fs::read_to_string(p.join("portugues.toml")).map_err(|e| e.to_string())?,
            )?,
            None => Config::default(),
        };
        Ok(Self {
            tem_config: marcada.is_some(),
            raiz,
            config,
        })
    }

    /// Project name for people.
    pub fn nome(&self) -> String {
        self.config
            .nome
            .clone()
            .filter(|n| !n.trim().is_empty())
            .or_else(|| self.raiz.file_name().map(|n| n.to_string_lossy().into()))
            .unwrap_or_else(|| "projeto".to_owned())
    }

    /// Project name for folders and packages: `Minha Loja` becomes `minha-loja`.
    pub fn apelido(&self) -> String {
        let limpo: String = dobrar_acentos(&self.nome())
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        let partes: Vec<&str> = limpo.split('-').filter(|p| !p.is_empty()).collect();
        if partes.is_empty() {
            "projeto".to_owned()
        } else {
            partes.join("-")
        }
    }

    /// Lists the `.ptg` files as paths relative to the root, in order.
    ///
    /// Without `portugues.toml` only the folder itself is read. This way a loose
    /// file in Downloads never makes the compiler walk through everything.
    pub fn arquivos(&self) -> io::Result<Vec<PathBuf>> {
        let mut saida = Vec::new();
        listar(
            &self.raiz,
            Path::new(""),
            self.tem_config,
            &[".ptg"],
            &mut saida,
        )?;
        saida.sort();
        Ok(saida)
    }

    /// Lists the files that `abra` and `rode` can use. Tables and texts are all listed.
    /// JSON, Python and R files may hold passwords: only the ones named in the code are listed.
    pub fn tabelas(&self, citado: impl Fn(&str) -> bool) -> io::Result<Vec<PathBuf>> {
        let mut saida = Vec::new();
        listar(
            &self.raiz,
            Path::new(""),
            self.tem_config,
            &[".csv", ".txt", ".json", ".py", ".R", ".r"],
            &mut saida,
        )?;
        saida.retain(|p| {
            let nome = p.to_string_lossy().replace('\\', "/");
            nome.ends_with(".csv") || nome.ends_with(".txt") || citado(&nome)
        });
        saida.sort();
        Ok(saida)
    }

    /// Target of a file: settings first, then the end of the name.
    pub fn destino(&self, relativo: &Path) -> Destino {
        let nome = relativo
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let caminho = relativo.to_string_lossy().replace('\\', "/");
        if let Some(d) = self
            .config
            .destinos
            .get(&caminho)
            .or_else(|| self.config.destinos.get(&nome))
        {
            return *d;
        }
        dividir_nome(&nome).1
    }
}

/// Splits `loja.web.ptg` into `loja` and its target.
pub fn dividir_nome(nome: &str) -> (&str, Destino) {
    let base = nome.strip_suffix(".ptg").unwrap_or(nome);
    if let Some((antes, fim)) = base.rsplit_once('.') {
        if let Some(d) = Destino::de_texto(fim) {
            if !antes.is_empty() {
                return (antes, d);
            }
        }
    }
    (base, Destino::Programa)
}

fn listar(
    raiz: &Path,
    pasta: &Path,
    fundo: bool,
    fins: &[&str],
    saida: &mut Vec<PathBuf>,
) -> io::Result<()> {
    for entrada in fs::read_dir(raiz.join(pasta))? {
        let entrada = entrada?;
        let nome = entrada.file_name().to_string_lossy().into_owned();
        // `file_type` does not follow links, so the walk never leaves the project.
        let tipo = entrada.file_type()?;
        if tipo.is_dir() {
            let pular = nome.starts_with('.')
                || ["output", "gerado", "node_modules", "target", "venv"].contains(&nome.as_str());
            if fundo && !pular {
                listar(raiz, &pasta.join(&nome), fundo, fins, saida)?;
            }
        } else if tipo.is_file() && fins.iter().any(|f| nome.ends_with(f) && nome != *f) {
            saida.push(pasta.join(&nome));
        }
    }
    Ok(())
}

/// Creates a small project with one page, one API and one program.
pub fn criar(pasta: &Path, idioma: Idioma) -> Result<(), String> {
    if pasta.exists() {
        return Err(format!(
            "A pasta `{}` já existe. Escolha outro nome.",
            pasta.display()
        ));
    }
    let nome = pasta
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "projeto".to_owned());
    let nome = nome.replace('\\', "\\\\").replace('"', "\\\"");
    let config = format!(
        "[projeto]\nnome = \"{nome}\"\nidioma = \"{}\"\n\n[aparencia]\ncor = \"azul\"        # azul, verde, rosa, roxo, laranja\ntema = \"auto\"       # auto, claro, escuro\nfonte = \"sistema\"   # sistema, leitura, codigo\ntamanho = \"normal\"  # normal, grande\nanimacoes = \"sim\"   # sim, nao\n",
        idioma.codigo()
    );
    let arquivos: [(&str, &str); 3] = match idioma {
        Idioma::Pt => [
            ("ola.ptg", include_str!("modelos/novo/ola.ptg")),
            (
                "contador.web.ptg",
                include_str!("modelos/novo/contador.web.ptg"),
            ),
            (
                "contas.api.ptg",
                include_str!("modelos/novo/contas.api.ptg"),
            ),
        ],
        Idioma::En => [
            ("hello.ptg", include_str!("modelos/novo/hello.ptg")),
            (
                "counter.web.ptg",
                include_str!("modelos/novo/counter.web.ptg"),
            ),
            ("math.api.ptg", include_str!("modelos/novo/math.api.ptg")),
        ],
        Idioma::Es => [
            ("hola.ptg", include_str!("modelos/novo/hola.ptg")),
            (
                "contador.web.ptg",
                include_str!("modelos/novo/contador-es.web.ptg"),
            ),
            (
                "cuentas.api.ptg",
                include_str!("modelos/novo/cuentas.api.ptg"),
            ),
        ],
    };
    let gravar = || -> io::Result<()> {
        fs::create_dir_all(pasta)?;
        fs::write(pasta.join("portugues.toml"), config)?;
        fs::write(pasta.join(".gitignore"), "output/\n")?;
        for (nome, texto) in arquivos {
            fs::write(pasta.join(nome), texto)?;
        }
        Ok(())
    };
    gravar().map_err(|e| format!("Não foi possível criar `{}`: {e}", pasta.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_paths_lose_only_the_long_prefix() {
        assert_eq!(sem_prefixo(r"\\?\C:\a\é.ptg"), Some(r"C:\a\é.ptg"));
        assert_eq!(sem_prefixo(r"\\?\UNC\servidor\a"), None);
        assert_eq!(sem_prefixo("/home/a"), None);
    }

    #[test]
    fn reads_settings_and_explains_mistakes() {
        let c = ler_config("[projeto]\nnome = \"Loja #1\" # nota\nidioma = \"es\"\n[aparência]\ncor = \"verde\"\n[destinos]\napp.ptg = \"web\"\n").expect("valid");
        assert_eq!(c.nome.as_deref(), Some("Loja #1"));
        assert_eq!(c.idioma, Idioma::Es);
        assert_eq!(c.aparencia["cor"], "verde");
        assert_eq!(c.destinos["app.ptg"], Destino::Web);
        assert!(ler_config("sem igual").is_err());
        assert!(ler_config("[aparencia]\ncor = \"preto\"")
            .expect_err("invalid")
            .contains("azul"));
    }

    #[test]
    fn target_comes_from_the_file_name() {
        assert_eq!(dividir_nome("loja.web.ptg"), ("loja", Destino::Web));
        assert_eq!(dividir_nome("contas.api.ptg"), ("contas", Destino::Api));
        assert_eq!(dividir_nome("ola.ptg"), ("ola", Destino::Programa));
        assert_eq!(
            dividir_nome("versao.1.ptg"),
            ("versao.1", Destino::Programa)
        );
    }
}
