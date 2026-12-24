//! CLI entry point for `ptg` (Português compiler, runner, translator, and watcher).
//! Ponto de entrada CLI `ptg` (compilador, executor, tradutor e observador).

mod executor;
mod observabilidade;
mod observador;
mod projeto;

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Instant, SystemTime};

use compilador::diagnostico::formatar_lista_json;
use compilador::{compilar, traduzir, verificar, Destino, Diagnostico, Idioma};

use executor::{Executor, ExecutorNode};
use observabilidade::ObservadorLog;
use observador::{detectar_alterados, FsReal, Relogio, RelogioReal};

const SAIDA_OK: u8 = 0;
const SAIDA_ERRO_COMPILACAO: u8 = 1;
const SAIDA_USO_INVALIDO: u8 = 2;
const SAIDA_ERRO_EXECUCAO: u8 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FormatoSaida {
    Texto,
    Json,
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        imprimir_ajuda();
        return ExitCode::from(SAIDA_USO_INVALIDO);
    }

    let cmd = args[0].as_str();
    let resto = &args[1..];
    let code = match cmd {
        "ajuda" | "help" | "ayuda" | "--help" | "-h" => {
            imprimir_ajuda();
            SAIDA_OK
        }
        "versao" | "versão" | "version" | "--version" | "-V" => {
            println!("ptg {}", env!("CARGO_PKG_VERSION"));
            SAIDA_OK
        }
        "novo" | "new" | "nuevo" => cmd_novo(resto),
        "executar" | "run" | "ejecutar" => cmd_executar(resto),
        "compilar" | "build" | "compila" => cmd_compilar(resto),
        "verificar" | "check" | "verifica" => cmd_verificar(resto),
        "observar" | "watch" => cmd_observar(resto),
        "traduzir" | "translate" | "traduce" => cmd_traduzir(resto),
        outro => {
            eprintln!("ERRO PTG-0904 — Comando desconhecido: `{outro}`.");
            eprintln!("Use `ptg ajuda` para ver os comandos disponíveis.");
            SAIDA_USO_INVALIDO
        }
    };
    ExitCode::from(code)
}

fn imprimir_ajuda() {
    println!(
        "ptg {} — Compilador da linguagem Português (PT / EN / ES)

Uso / Usage:
  ptg novo <pasta> [--idioma pt|en|es]              Cria projeto completo (GUIA.md, exemplos PT/EN/ES, web e backend)
  ptg executar <arquivo.ptg> [--verboso]            Compila e executa com Node.js
  ptg compilar <arquivo|pasta> [--destino web|backend] [--saida dir]
  ptg verificar <arquivo|pasta> [--formato texto|json]
  ptg observar <pasta|arquivo.ptg> [--verboso]      Recompila automaticamente ao salvar
  ptg traduzir <arquivo.ptg> --para pt|en|es [--escrever]
  ptg versao                                        Mostra a versão
  ptg ajuda                                         Mostra esta ajuda

Exemplos rápidos:
  ptg novo meu-app
  ptg executar meu-app/exemplos/ola.ptg
  ptg verificar meu-app/exemplos/erro_tipo.ptg
  ptg compilar meu-app
  ptg traduzir meu-app/exemplos/ola.ptg --para es

Aliases EN/ES: new/nuevo, run/ejecutar, build/compila, check/verifica, watch, translate/traduce",
        env!("CARGO_PKG_VERSION")
    );
}

fn ler_flags_comuns(args: &[String]) -> (Option<String>, FormatoSaida, bool) {
    let mut alvo = None;
    let mut formato = FormatoSaida::Texto;
    let mut verboso = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--verboso" | "--verbose" => verboso = true,
            "--formato" | "--format" => {
                if let Some(v) = args.get(i + 1) {
                    if v.eq_ignore_ascii_case("json") {
                        formato = FormatoSaida::Json;
                    }
                    i += 1;
                }
            }
            s if !s.starts_with('-') && alvo.is_none() => alvo = Some(s.to_owned()),
            _ => {}
        }
        i += 1;
    }
    (alvo, formato, verboso)
}

fn cmd_novo(args: &[String]) -> u8 {
    let mut pasta: Option<String> = None;
    let mut idioma = Idioma::Pt;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--idioma" | "--language" => {
                let Some(val) = args.get(i + 1) else {
                    eprintln!("ERRO PTG-0904 — Faltou informar o idioma após --idioma.");
                    return SAIDA_USO_INVALIDO;
                };
                let Some(id) = Idioma::de_codigo(val) else {
                    eprintln!("ERRO PTG-0904 — Idioma inválido `{val}` (use pt, en ou es).");
                    return SAIDA_USO_INVALIDO;
                };
                idioma = id;
                i += 1;
            }
            s if !s.starts_with('-') && pasta.is_none() => pasta = Some(s.to_owned()),
            outro => {
                eprintln!("ERRO PTG-0904 — Argumento inesperado: `{outro}`.");
                return SAIDA_USO_INVALIDO;
            }
        }
        i += 1;
    }
    let Some(pasta) = pasta else {
        eprintln!("Uso: ptg novo <pasta> [--idioma pt|en|es]");
        return SAIDA_USO_INVALIDO;
    };
    match projeto::criar_projeto(Path::new(&pasta), idioma) {
        Ok(()) => {
            println!("Projeto criado em `{pasta}` ({}).", idioma.codigo());
            println!("Próximo passo: ptg compilar {pasta}");
            SAIDA_OK
        }
        Err(msg) => {
            eprintln!("ERRO PTG-0902 — {msg}");
            SAIDA_ERRO_EXECUCAO
        }
    }
}

fn cmd_executar(args: &[String]) -> u8 {
    let (Some(alvo), formato, verboso) = ler_flags_comuns(args) else {
        eprintln!("Uso: ptg executar <arquivo.ptg>");
        return SAIDA_USO_INVALIDO;
    };
    let log = ObservadorLog::novo(verboso);
    let caminho = Path::new(&alvo);
    if !caminho.is_file() {
        eprintln!("ERRO PTG-0902 — Arquivo não encontrado: `{alvo}`.");
        return SAIDA_ERRO_EXECUCAO;
    }
    let Some(mjs_path) = compilar_arquivo_para_destino(caminho, None, None, formato, &log) else {
        return SAIDA_ERRO_COMPILACAO;
    };
    let exec = ExecutorNode;
    match exec.executar_mjs(&mjs_path) {
        Ok(0) => SAIDA_OK,
        Ok(code) => {
            log.registrar("execucao", &format!("node_exit={code}"));
            SAIDA_ERRO_EXECUCAO
        }
        Err(err) => {
            eprintln!(
                "ERRO {} — {}\nSugestão: {}",
                err.codigo, err.mensagem, err.sugestao
            );
            SAIDA_ERRO_EXECUCAO
        }
    }
}

fn cmd_compilar(args: &[String]) -> u8 {
    let mut alvo: Option<String> = None;
    let mut destino_override: Option<Destino> = None;
    let mut saida_dir: Option<PathBuf> = None;
    let mut formato = FormatoSaida::Texto;
    let mut verboso = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--destino" | "--target" => {
                let Some(val) = args.get(i + 1) else {
                    eprintln!("ERRO PTG-0904 — Faltou valor após --destino (web ou backend).");
                    return SAIDA_USO_INVALIDO;
                };
                match Destino::de_texto(val) {
                    Some(d) => destino_override = Some(d),
                    None => {
                        eprintln!("ERRO PTG-0904 — Destino inválido `{val}` (use web ou backend).");
                        return SAIDA_USO_INVALIDO;
                    }
                }
                i += 1;
            }
            "--saida" | "--out" => {
                let Some(val) = args.get(i + 1) else {
                    eprintln!("ERRO PTG-0902 — Faltou pasta após --saida.");
                    return SAIDA_USO_INVALIDO;
                };
                saida_dir = Some(PathBuf::from(val));
                i += 1;
            }
            "--formato" | "--format" => {
                if let Some(v) = args.get(i + 1) {
                    if v.eq_ignore_ascii_case("json") {
                        formato = FormatoSaida::Json;
                    }
                    i += 1;
                }
            }
            "--verboso" | "--verbose" => verboso = true,
            s if !s.starts_with('-') && alvo.is_none() => alvo = Some(s.to_owned()),
            outro => {
                eprintln!("ERRO PTG-0904 — Argumento inesperado: `{outro}`.");
                return SAIDA_USO_INVALIDO;
            }
        }
        i += 1;
    }

    let Some(alvo) = alvo else {
        eprintln!("Uso: ptg compilar <arquivo.ptg|pasta> [--destino web|backend] [--saida dir]");
        return SAIDA_USO_INVALIDO;
    };
    let log = ObservadorLog::novo(verboso);
    let caminho = Path::new(&alvo);

    if caminho.is_file() {
        return if compilar_arquivo_para_destino(
            caminho,
            destino_override,
            saida_dir.as_deref(),
            formato,
            &log,
        )
        .is_some()
        {
            SAIDA_OK
        } else {
            SAIDA_ERRO_COMPILACAO
        };
    }

    if caminho.is_dir() {
        let arquivos = match projeto::listar_arquivos_ptg(caminho) {
            Ok(a) => a,
            Err(e) => {
                eprintln!("ERRO PTG-0902 — Não foi possível listar `{alvo}`: {e}");
                return SAIDA_ERRO_EXECUCAO;
            }
        };
        if arquivos.is_empty() {
            eprintln!("ERRO PTG-0902 — Nenhum arquivo `.ptg` encontrado em `{alvo}`.");
            return SAIDA_ERRO_EXECUCAO;
        }
        let mut falhou = false;
        for arq in arquivos {
            if compilar_arquivo_para_destino(
                &arq,
                destino_override,
                saida_dir.as_deref(),
                formato,
                &log,
            )
            .is_none()
            {
                falhou = true;
            }
        }
        return if falhou {
            SAIDA_ERRO_COMPILACAO
        } else {
            SAIDA_OK
        };
    }

    eprintln!("ERRO PTG-0902 — Caminho não encontrado: `{alvo}`.");
    SAIDA_ERRO_EXECUCAO
}

fn cmd_verificar(args: &[String]) -> u8 {
    let (Some(alvo), formato, verboso) = ler_flags_comuns(args) else {
        eprintln!("Uso: ptg verificar <arquivo.ptg|pasta> [--formato texto|json]");
        return SAIDA_USO_INVALIDO;
    };
    let log = ObservadorLog::novo(verboso);
    let caminho = Path::new(&alvo);
    let arquivos = if caminho.is_file() {
        vec![caminho.to_path_buf()]
    } else if caminho.is_dir() {
        match projeto::listar_arquivos_ptg(caminho) {
            Ok(a) => a,
            Err(e) => {
                eprintln!("ERRO PTG-0902 — Não foi possível listar `{alvo}`: {e}");
                return SAIDA_ERRO_EXECUCAO;
            }
        }
    } else {
        eprintln!("ERRO PTG-0902 — Caminho não encontrado: `{alvo}`.");
        return SAIDA_ERRO_EXECUCAO;
    };

    let mut tem_erro = false;
    for arq in arquivos {
        let inicio = Instant::now();
        let fonte = match fs::read_to_string(&arq) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("ERRO PTG-0902 — Falha ao ler `{}`: {e}", arq.display());
                return SAIDA_ERRO_EXECUCAO;
            }
        };
        let (idioma, diags) = verificar(&fonte);
        let nome = arq.display().to_string();
        log.registrar(
            "verificar",
            &format!(
                "arquivo={nome} idioma={} diags={} ms={:.2}",
                idioma.codigo(),
                diags.len(),
                inicio.elapsed().as_secs_f64() * 1000.0
            ),
        );
        if !diags.is_empty() {
            exibir_diagnosticos(&nome, &fonte, idioma, &diags, formato);
            if diags.iter().any(Diagnostico::eh_erro) {
                tem_erro = true;
            }
        }
    }
    if tem_erro {
        SAIDA_ERRO_COMPILACAO
    } else {
        SAIDA_OK
    }
}

fn cmd_observar(args: &[String]) -> u8 {
    let (Some(alvo), formato, verboso) = ler_flags_comuns(args) else {
        eprintln!("Uso: ptg observar <pasta|arquivo.ptg>");
        return SAIDA_USO_INVALIDO;
    };
    let caminho = Path::new(&alvo);
    if !caminho.exists() {
        eprintln!("ERRO PTG-0902 — Caminho não encontrado: `{alvo}`.");
        return SAIDA_ERRO_EXECUCAO;
    }

    let log = ObservadorLog::novo(verboso);
    let fs_real = FsReal;
    let relogio = RelogioReal;
    let mut estado: BTreeMap<PathBuf, SystemTime> = BTreeMap::new();
    println!("Observando `{alvo}` (Ctrl+C para sair)...");

    loop {
        match detectar_alterados(&fs_real, caminho, &mut estado) {
            Ok(alterados) => {
                for arq in alterados {
                    println!("Mudança detectada: {}", arq.display());
                    let _ = compilar_arquivo_para_destino(&arq, None, None, formato, &log);
                }
            }
            Err(e) => {
                eprintln!("ERRO PTG-0902 — Falha ao observar `{alvo}`: {e}");
            }
        }
        relogio.dormir(300);
    }
}

fn cmd_traduzir(args: &[String]) -> u8 {
    let mut alvo: Option<String> = None;
    let mut para: Option<Idioma> = None;
    let mut escrever = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--para" | "--to" => {
                let Some(val) = args.get(i + 1) else {
                    eprintln!("ERRO PTG-0904 — Faltou idioma após --para (pt, en ou es).");
                    return SAIDA_USO_INVALIDO;
                };
                match Idioma::de_codigo(val) {
                    Some(id) => para = Some(id),
                    None => {
                        eprintln!("ERRO PTG-0904 — Idioma inválido `{val}` (use pt, en ou es).");
                        return SAIDA_USO_INVALIDO;
                    }
                }
                i += 1;
            }
            "--escrever" | "--write" => escrever = true,
            s if !s.starts_with('-') && alvo.is_none() => alvo = Some(s.to_owned()),
            outro => {
                eprintln!("ERRO PTG-0904 — Argumento inesperado: `{outro}`.");
                return SAIDA_USO_INVALIDO;
            }
        }
        i += 1;
    }

    let (Some(alvo), Some(destino)) = (alvo, para) else {
        eprintln!("Uso: ptg traduzir <arquivo.ptg> --para pt|en|es [--escrever]");
        return SAIDA_USO_INVALIDO;
    };

    let fonte = match fs::read_to_string(&alvo) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("ERRO PTG-0902 — Falha ao ler `{alvo}`: {e}");
            return SAIDA_ERRO_EXECUCAO;
        }
    };

    match traduzir(&fonte, destino) {
        Ok(traduzido) => {
            if escrever {
                if let Err(e) = fs::write(&alvo, &traduzido) {
                    eprintln!("ERRO PTG-0902 — Falha ao gravar `{alvo}`: {e}");
                    return SAIDA_ERRO_EXECUCAO;
                }
                println!("Arquivo `{alvo}` traduzido para {}.", destino.codigo());
            } else {
                print!("{traduzido}");
            }
            SAIDA_OK
        }
        Err(diags) => {
            exibir_diagnosticos(&alvo, &fonte, Idioma::Pt, &diags, FormatoSaida::Texto);
            SAIDA_ERRO_COMPILACAO
        }
    }
}

fn compilar_arquivo_para_destino(
    caminho: &Path,
    destino_override: Option<Destino>,
    saida_override: Option<&Path>,
    formato: FormatoSaida,
    log: &ObservadorLog,
) -> Option<PathBuf> {
    let inicio = Instant::now();
    let dir_base = caminho.parent().unwrap_or_else(|| Path::new("."));
    let config = match projeto::carregar_config(dir_base) {
        Ok(c) => c,
        Err(msg) => {
            eprintln!("ERRO PTG-0903 — {msg}");
            return None;
        }
    };
    let destino = destino_override.unwrap_or_else(|| projeto::detectar_destino(caminho, &config));
    let nome_fonte = caminho
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("programa.ptg");
    let nome_js = projeto::nome_saida_js(caminho);

    let fonte = match fs::read_to_string(caminho) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("ERRO PTG-0902 — Falha ao ler `{}`: {e}", caminho.display());
            return None;
        }
    };

    match compilar(&fonte, nome_fonte, &nome_js, destino) {
        Ok(saida) => {
            if !saida.avisos.is_empty() {
                exibir_diagnosticos(
                    &caminho.display().to_string(),
                    &fonte,
                    saida.idioma,
                    &saida.avisos,
                    formato,
                );
            }
            let pasta_saida = match saida_override {
                Some(p) => p.to_path_buf(),
                None => dir_base.join("gerado").join(destino.pasta()),
            };
            if let Err(e) = fs::create_dir_all(&pasta_saida) {
                eprintln!(
                    "ERRO PTG-0902 — Falha ao criar `{}`: {e}",
                    pasta_saida.display()
                );
                return None;
            }
            let caminho_js = pasta_saida.join(&nome_js);
            let caminho_map = pasta_saida.join(format!("{nome_js}.map"));
            let caminho_rt = pasta_saida.join("ptg_runtime.mjs");

            if let Err(e) = fs::write(&caminho_js, &saida.artefatos.codigo_js)
                .and_then(|_| fs::write(&caminho_map, &saida.artefatos.mapa_fonte))
                .and_then(|_| fs::write(&caminho_rt, &saida.artefatos.runtime_js))
            {
                eprintln!(
                    "ERRO PTG-0902 — Falha ao gravar arquivos em `{}`: {e}",
                    pasta_saida.display()
                );
                return None;
            }

            if let Some(html) = &saida.artefatos.html {
                let caminho_html = pasta_saida.join("index.html");
                if let Err(e) = fs::write(&caminho_html, html) {
                    eprintln!("ERRO PTG-0902 — Falha ao gravar index.html: {e}");
                    return None;
                }
            }

            log.registrar(
                "compilar",
                &format!(
                    "arquivo={nome_fonte} destino={} idioma={} tokens={} itens={} ms={:.2} saida={}",
                    destino.pasta(),
                    saida.idioma.codigo(),
                    saida.metricas.tokens,
                    saida.metricas.itens,
                    inicio.elapsed().as_secs_f64() * 1000.0,
                    caminho_js.display()
                ),
            );
            Some(caminho_js)
        }
        Err((idioma, diags)) => {
            exibir_diagnosticos(
                &caminho.display().to_string(),
                &fonte,
                idioma,
                &diags,
                formato,
            );
            None
        }
    }
}

fn exibir_diagnosticos(
    arquivo: &str,
    fonte: &str,
    idioma: Idioma,
    diags: &[Diagnostico],
    formato: FormatoSaida,
) {
    match formato {
        FormatoSaida::Json => eprintln!("{}", formatar_lista_json(arquivo, diags)),
        FormatoSaida::Texto => {
            for d in diags {
                eprintln!("{}", d.formatar_texto(arquivo, fonte, idioma));
            }
        }
    }
}
