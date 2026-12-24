//! Command `ptg`: creates, checks, builds, runs and translates `.ptg` projects.
//! Comando `ptg`: cria, verifica, compila, executa e traduz projetos `.ptg`.

mod painel;
mod projeto;
mod repositorio;

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::thread;
use std::time::{Duration, SystemTime};

use compilador::{traduzir, verificar, Destino, Diagnostico, Idioma};
use projeto::Projeto;
use repositorio::{gerar, Resultado};

const OK: u8 = 0;
const ERRO_NO_CODIGO: u8 = 1;
const USO_ERRADO: u8 = 2;
const ERRO_AO_EXECUTAR: u8 = 3;

const AJUDA: &str = "Uso:
  ptg novo <pasta> [--idioma pt|en|es]     Cria um projeto
  ptg executar <arquivo.ptg>               Compila e roda um programa
  ptg compilar [arquivo ou pasta]          Atualiza a pasta output/<projeto>
  ptg observar [pasta]                     Compila de novo a cada mudança
  ptg verificar [arquivo ou pasta]         Mostra os erros sem gerar arquivos
  ptg traduzir <arquivo> --para pt|en|es [--escrever]
  ptg painel                               Abre o painel no navegador
  ptg versao

Opções de compilar, observar e verificar:
  --formato json     Mostra os erros em JSON
  --saida <pasta>    Usa outra pasta no lugar de output

O final do nome escolhe onde o arquivo roda:
  .ptg   .web.ptg   .api.ptg   .webhook.ptg   .mcp.ptg

EN: new, run, build, watch, check, translate --to, panel
ES: nuevo, ejecutar, compila, observar, verifica, traduce, panel";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some((comando, resto)) = args.split_first() else {
        println!("ptg {}\n\n{AJUDA}", env!("CARGO_PKG_VERSION"));
        return ExitCode::from(USO_ERRADO);
    };
    let codigo = match comando.as_str() {
        "ajuda" | "help" | "ayuda" | "--help" | "-h" => {
            println!("ptg {}\n\n{AJUDA}", env!("CARGO_PKG_VERSION"));
            Ok(OK)
        }
        "versao" | "versão" | "version" | "versión" | "--version" | "-V" => {
            println!("ptg {}", env!("CARGO_PKG_VERSION"));
            Ok(OK)
        }
        "novo" | "new" | "nuevo" => cmd_novo(resto),
        "executar" | "run" | "ejecutar" => cmd_executar(resto),
        "compilar" | "build" | "compila" => cmd_compilar(resto),
        "verificar" | "check" | "verifica" => cmd_verificar(resto),
        "observar" | "watch" => cmd_observar(resto),
        "traduzir" | "translate" | "traduce" => cmd_traduzir(resto),
        "painel" | "panel" => Err(Falha::uso(
            "O painel vem com o pacote npm. Instale com `npm install -g ./pacotes/npm`.",
        )),
        outro => Err(Falha::uso(format!(
            "O comando `{outro}` não existe. Veja a lista com `ptg ajuda`."
        ))),
    };
    match codigo {
        Ok(c) => ExitCode::from(c),
        Err(f) => {
            eprintln!("ERRO {} — {}", f.codigo, f.mensagem);
            ExitCode::from(f.saida)
        }
    }
}

/// Problem outside the code: wrong use, missing file or missing program.
struct Falha {
    codigo: &'static str,
    mensagem: String,
    saida: u8,
}

impl Falha {
    fn uso(m: impl Into<String>) -> Self {
        Self {
            codigo: "PTG-0904",
            mensagem: m.into(),
            saida: USO_ERRADO,
        }
    }

    fn arquivo(m: impl Into<String>) -> Self {
        let mensagem = m.into();
        Self {
            codigo: if mensagem.starts_with("portugues.toml") {
                "PTG-0903"
            } else {
                "PTG-0902"
            },
            mensagem,
            saida: ERRO_AO_EXECUTAR,
        }
    }
}

/// Command options. Unknown ones are refused, so a typo is never ignored.
#[derive(Default)]
struct Opcoes {
    alvo: Option<String>,
    valores: BTreeMap<&'static str, String>,
    escrever: bool,
}

fn ler_opcoes(args: &[String], aceitas: &[&str]) -> Result<Opcoes, Falha> {
    let mut o = Opcoes::default();
    let mut i = args.iter();
    while let Some(a) = i.next() {
        let nome = match a.as_str() {
            "--idioma" | "--language" => "idioma",
            "--para" | "--to" => "para",
            "--formato" | "--format" => "formato",
            "--saida" | "--saída" | "--out" => "saida",
            "--escrever" | "--write" => "escrever",
            outro if outro.starts_with('-') => "",
            _ if o.alvo.is_none() => {
                o.alvo = Some(a.clone());
                continue;
            }
            _ => "",
        };
        if nome.is_empty() || !aceitas.contains(&nome) {
            return Err(Falha::uso(format!(
                "Não entendemos `{a}`. Veja as opções com `ptg ajuda`."
            )));
        }
        if nome == "escrever" {
            o.escrever = true;
            continue;
        }
        let valor = i
            .next()
            .ok_or_else(|| Falha::uso(format!("Faltou um valor depois de `{a}`.")))?;
        o.valores.insert(nome, valor.clone());
    }
    Ok(o)
}

impl Opcoes {
    fn json(&self) -> Result<bool, Falha> {
        match self.valores.get("formato").map(String::as_str) {
            None | Some("texto" | "text") => Ok(false),
            Some("json") => Ok(true),
            Some(v) => Err(Falha::uso(format!(
                "`{v}` não é um formato. Use `texto` ou `json`."
            ))),
        }
    }

    fn idioma(&self, nome: &str) -> Result<Option<Idioma>, Falha> {
        self.valores
            .get(nome)
            .map(|v| {
                Idioma::de_codigo(v)
                    .ok_or_else(|| Falha::uso(format!("`{v}` não é um idioma. Use pt, en ou es.")))
            })
            .transpose()
    }

    fn caminho(&self) -> &Path {
        Path::new(self.alvo.as_deref().unwrap_or("."))
    }

    fn saida(&self) -> Option<&Path> {
        self.valores.get("saida").map(Path::new)
    }
}

fn cmd_novo(args: &[String]) -> Result<u8, Falha> {
    let o = ler_opcoes(args, &["idioma"])?;
    let pasta = o
        .alvo
        .clone()
        .ok_or_else(|| Falha::uso("Diga o nome da pasta: `ptg novo meu-projeto`."))?;
    projeto::criar(Path::new(&pasta), o.idioma("idioma")?.unwrap_or_default())
        .map_err(Falha::arquivo)?;
    println!("Projeto criado em `{pasta}`.\nPróximo passo: ptg compilar \"{pasta}\"");
    Ok(OK)
}

fn abrir_e_gerar(o: &Opcoes) -> Result<Resultado, Falha> {
    let projeto = Projeto::abrir(o.caminho()).map_err(Falha::arquivo)?;
    gerar(&projeto, o.saida()).map_err(Falha::arquivo)
}

fn cmd_compilar(args: &[String]) -> Result<u8, Falha> {
    let o = ler_opcoes(args, &["formato", "saida"])?;
    let json = o.json()?;
    let r = abrir_e_gerar(&o)?;
    Ok(mostrar_resultado(&r, json))
}

/// Shows the errors and where the repository is.
fn mostrar_resultado(r: &Resultado, json: bool) -> u8 {
    let achados: Vec<Achado> = r
        .arquivos
        .iter()
        .map(|a| Achado {
            nome: a.relativo.to_string_lossy().replace('\\', "/"),
            fonte: &a.fonte,
            idioma: a.idioma,
            diagnosticos: &a.diagnosticos,
        })
        .collect();
    let erros = mostrar(&achados, json);
    if !json {
        if erros == 0 {
            println!("Pronto: {}", perto(&r.pasta));
        } else {
            eprintln!(
                "{erros} erro(s). Os arquivos sem erro foram atualizados em {}",
                perto(&r.pasta)
            );
        }
    }
    if erros == 0 {
        OK
    } else {
        ERRO_NO_CODIGO
    }
}

/// Path from the current folder, shorter and equal on every system.
fn perto(caminho: &Path) -> String {
    let aqui = env::current_dir().and_then(|p| projeto::completo(&p));
    let curto = aqui.ok().and_then(|a| caminho.strip_prefix(a).ok());
    curto.unwrap_or(caminho).display().to_string()
}

struct Achado<'a> {
    nome: String,
    fonte: &'a str,
    idioma: Idioma,
    diagnosticos: &'a [Diagnostico],
}

/// Prints diagnostics and returns the number of errors. JSON goes to the normal
/// output, always as one list, even when there is nothing to show.
fn mostrar(achados: &[Achado], json: bool) -> usize {
    let mut itens = Vec::new();
    let mut erros = 0;
    for a in achados {
        for d in a.diagnosticos {
            erros += usize::from(d.eh_erro());
            if json {
                itens.push(d.formatar_json(&a.nome));
            } else {
                eprintln!("{}", d.formatar_texto(&a.nome, a.fonte, a.idioma));
            }
        }
    }
    if json {
        println!("[{}]", itens.join(","));
    }
    erros
}

fn cmd_executar(args: &[String]) -> Result<u8, Falha> {
    let o = ler_opcoes(args, &[])?;
    let alvo = o
        .alvo
        .clone()
        .ok_or_else(|| Falha::uso("Diga o arquivo: `ptg executar ola.ptg`."))?;
    let completo = projeto::completo(Path::new(&alvo))
        .ok()
        .filter(|c| c.is_file())
        .ok_or_else(|| Falha::arquivo(format!("Não encontramos o arquivo `{alvo}`.")))?;
    let projeto = Projeto::abrir(&completo).map_err(Falha::arquivo)?;
    let r = gerar(&projeto, None).map_err(Falha::arquivo)?;
    let arquivo = r
        .arquivos
        .iter()
        .find(|a| projeto.raiz.join(&a.relativo) == completo)
        .ok_or_else(|| Falha::arquivo(format!("`{alvo}` não é um arquivo `.ptg` do projeto.")))?;
    mostrar(
        &[Achado {
            nome: alvo,
            fonte: &arquivo.fonte,
            idioma: arquivo.idioma,
            diagnosticos: &arquivo.diagnosticos,
        }],
        false,
    );
    let Some(modulo) = &arquivo.modulo else {
        return Ok(ERRO_NO_CODIGO);
    };
    let entrada = if arquivo.destino == Destino::Programa {
        modulo.clone()
    } else {
        println!("Este arquivo roda no servidor. Para desligar, aperte Ctrl + C.");
        r.pasta.join("src").join("servidor.mjs")
    };
    rodar(&entrada)
}

/// `/mnt/c/pasta/a.mjs` becomes `C:/pasta/a.mjs`. Other paths do not exist on Windows.
fn caminho_windows(caminho: &Path) -> Option<String> {
    let resto = caminho.to_str()?.strip_prefix("/mnt/")?;
    let (disco, resto) = resto.split_once('/')?;
    let letra = disco.len() == 1 && disco.as_bytes()[0].is_ascii_alphabetic();
    letra.then(|| format!("{}:/{resto}", disco.to_uppercase()))
}

fn rodar(modulo: &Path) -> Result<u8, Falha> {
    // On Windows, `ptg` runs inside WSL, but the program runs on the Node.js of Windows.
    // This way it finds what is on in Windows, such as a local AI.
    let no_windows = env::var_os("PTG_NODE_WINDOWS")
        .filter(|n| Path::new(n).is_file())
        .zip(
            fs::canonicalize(modulo)
                .ok()
                .and_then(|m| caminho_windows(&m)),
        );
    let mut comando = match &no_windows {
        Some((node, _)) => Command::new(node),
        None => Command::new("node"),
    };
    comando.arg("--disable-warning=ExperimentalWarning");
    match &no_windows {
        Some((_, caminho)) => comando.arg(caminho),
        None => comando.arg(modulo),
    };
    match comando.status() {
        Ok(s) if s.success() => Ok(OK),
        Ok(_) => Ok(ERRO_AO_EXECUTAR),
        Err(e) if e.kind() == ErrorKind::NotFound => Err(Falha {
            codigo: "PTG-0901",
            mensagem: "O Node.js não foi encontrado. Instale em https://nodejs.org ou pelo painel."
                .to_owned(),
            saida: ERRO_AO_EXECUTAR,
        }),
        Err(e) => Err(Falha::arquivo(format!(
            "Não foi possível abrir o Node.js: {e}"
        ))),
    }
}

fn cmd_verificar(args: &[String]) -> Result<u8, Falha> {
    let o = ler_opcoes(args, &["formato"])?;
    let json = o.json()?;
    let alvo = o.caminho();
    let nomes: Vec<PathBuf> = if alvo.is_file() {
        vec![alvo.to_path_buf()]
    } else {
        let p = Projeto::abrir(alvo).map_err(Falha::arquivo)?;
        p.arquivos()
            .map_err(|e| Falha::arquivo(e.to_string()))?
            .into_iter()
            .map(|r| p.raiz.join(r))
            .collect()
    };
    let mut lidos = Vec::new();
    for nome in nomes {
        let fonte = ler(&nome)?;
        let (idioma, diagnosticos) = verificar(&fonte);
        lidos.push((nome, fonte, idioma, diagnosticos));
    }
    let achados: Vec<Achado> = lidos
        .iter()
        .map(|(nome, fonte, idioma, diagnosticos)| Achado {
            nome: nome.display().to_string(),
            fonte,
            idioma: *idioma,
            diagnosticos,
        })
        .collect();
    let erros = mostrar(&achados, json);
    if erros > 0 {
        return Ok(ERRO_NO_CODIGO);
    }
    if !json {
        println!("Nenhum erro em {} arquivo(s).", achados.len());
    }
    Ok(OK)
}

fn ler(caminho: &Path) -> Result<String, Falha> {
    fs::read_to_string(caminho).map_err(|e| {
        Falha::arquivo(match e.kind() {
            ErrorKind::NotFound => format!("Não encontramos `{}`.", caminho.display()),
            ErrorKind::InvalidData => {
                format!("`{}` não está em UTF-8. Salve em UTF-8.", caminho.display())
            }
            _ => format!("Não foi possível ler `{}`: {e}", caminho.display()),
        })
    })
}

fn cmd_observar(args: &[String]) -> Result<u8, Falha> {
    let o = ler_opcoes(args, &["formato", "saida"])?;
    let json = o.json()?;
    let mut antes = None;
    eprintln!(
        "Observando `{}`. Para sair, aperte Ctrl + C.",
        o.caminho().display()
    );
    loop {
        let agora = retrato(o.caminho());
        if antes.as_ref() != Some(&agora) {
            match abrir_e_gerar(&o) {
                Ok(r) => {
                    mostrar_resultado(&r, json);
                }
                Err(f) => eprintln!("ERRO {} — {}", f.codigo, f.mensagem),
            }
            antes = Some(agora);
        }
        thread::sleep(Duration::from_millis(300));
    }
}

/// Files of the project and when each one changed. Finds new and deleted files too.
fn retrato(alvo: &Path) -> BTreeMap<PathBuf, SystemTime> {
    let Ok(p) = Projeto::abrir(alvo) else {
        return BTreeMap::new();
    };
    let mut nomes = p.arquivos().unwrap_or_default();
    nomes.extend(p.tabelas(|_| true).unwrap_or_default());
    nomes.push(PathBuf::from("portugues.toml"));
    nomes
        .into_iter()
        .filter_map(|n| {
            let quando = fs::metadata(p.raiz.join(&n)).ok()?.modified().ok()?;
            Some((n, quando))
        })
        .collect()
}

fn cmd_traduzir(args: &[String]) -> Result<u8, Falha> {
    let o = ler_opcoes(args, &["para", "escrever"])?;
    let (Some(alvo), Some(destino)) = (o.alvo.clone(), o.idioma("para")?) else {
        return Err(Falha::uso("Use: `ptg traduzir ola.ptg --para en`."));
    };
    let fonte = ler(Path::new(&alvo))?;
    match traduzir(&fonte, destino) {
        Ok(novo) if o.escrever => {
            fs::write(&alvo, novo)
                .map_err(|e| Falha::arquivo(format!("Não foi possível gravar `{alvo}`: {e}")))?;
            println!("`{alvo}` traduzido para {}.", destino.codigo());
            Ok(OK)
        }
        Ok(novo) => {
            print!("{novo}");
            Ok(OK)
        }
        Err(diagnosticos) => {
            mostrar(
                &[Achado {
                    nome: alvo,
                    fonte: &fonte,
                    idioma: verificar(&fonte).0,
                    diagnosticos: &diagnosticos,
                }],
                false,
            );
            Ok(ERRO_NO_CODIGO)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_path_only_for_windows_disks() {
        let w = |p: &str| caminho_windows(Path::new(p));
        assert_eq!(
            w("/mnt/c/Meus Programas/é.mjs").as_deref(),
            Some("C:/Meus Programas/é.mjs")
        );
        assert_eq!(w("/mnt/dados/a.mjs"), None);
        assert_eq!(w("/home/ana/a.mjs"), None);
    }
}
