//! Project configuration (`portugues.toml`), destination detection, and scaffolding.
//! Configuração de projeto (`portugues.toml`), detecção de destino e geração de pastas.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use compilador::{Destino, Idioma};

/// Parsed minimal configuration from `portugues.toml`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConfigProjeto {
    /// Project name (optional).
    pub nome: Option<String>,
    /// Default surface language.
    pub idioma_padrao: Idioma,
    /// Explicit per-file target overrides (filename -> `web` | `backend`).
    pub destinos: BTreeMap<String, Destino>,
}

/// Parses a minimal subset of TOML without external dependencies.
/// Rejects malformed lines with a human-readable message (`PTG-0903`).
pub fn parse_toml_minimo(texto: &str) -> Result<ConfigProjeto, String> {
    let mut cfg = ConfigProjeto::default();
    let mut secao = String::new();

    for (idx, linha_bruta) in texto.lines().enumerate() {
        let linha = match linha_bruta.find('#') {
            Some(pos) => &linha_bruta[..pos],
            None => linha_bruta,
        }
        .trim();

        if linha.is_empty() {
            continue;
        }
        if linha.starts_with('[') && linha.ends_with(']') {
            secao = linha[1..linha.len() - 1].trim().to_ascii_lowercase();
            continue;
        }
        let Some((chave_raw, val_raw)) = linha.split_once('=') else {
            return Err(format!(
                "Linha {} inválida em portugues.toml: esperado `chave = \"valor\"`.",
                idx + 1
            ));
        };
        let chave = chave_raw.trim().trim_matches('"');
        let valor = val_raw.trim().trim_matches('"');

        match (secao.as_str(), chave) {
            ("" | "projeto" | "project", "nome" | "name") => {
                cfg.nome = Some(valor.to_owned());
            }
            ("" | "projeto" | "project", "idioma" | "language") => {
                cfg.idioma_padrao = Idioma::de_codigo(valor).ok_or_else(|| {
                    format!(
                        "Linha {} em portugues.toml: idioma desconhecido `{valor}` (use pt, en ou es).",
                        idx + 1
                    )
                })?;
            }
            ("destinos" | "targets", arquivo) => {
                let dest = Destino::de_texto(valor).ok_or_else(|| {
                    format!(
                        "Linha {} em portugues.toml: destino inválido `{valor}` (use web ou backend).",
                        idx + 1
                    )
                })?;
                cfg.destinos.insert(arquivo.to_owned(), dest);
            }
            _ => {
                // Ignore unknown forward-compatible keys cleanly / Ignora chaves futuras.
            }
        }
    }
    Ok(cfg)
}

/// Loads `portugues.toml` from `dir` when present; returns defaults if absent.
pub fn carregar_config(dir: &Path) -> Result<ConfigProjeto, String> {
    let arq = dir.join("portugues.toml");
    if !arq.exists() {
        return Ok(ConfigProjeto::default());
    }
    let texto = fs::read_to_string(&arq)
        .map_err(|e| format!("Não foi possível ler {}: {e}", arq.display()))?;
    parse_toml_minimo(&texto)
}

/// Detects the compilation target from `config` override or filename suffix.
/// `*.web.ptg` -> `Web`; `*.backend.ptg` or plain `*.ptg` -> `Backend`.
pub fn detectar_destino(caminho: &Path, config: &ConfigProjeto) -> Destino {
    if let Some(nome) = caminho.file_name().and_then(|n| n.to_str()) {
        if let Some(&dest) = config.destinos.get(nome) {
            return dest;
        }
        if nome.ends_with(".web.ptg") {
            return Destino::Web;
        }
        if nome.ends_with(".backend.ptg") {
            return Destino::Backend;
        }
    }
    Destino::Backend
}

/// Lists `.ptg` files inside `dir`, skipping generated/legacy directories.
pub fn listar_arquivos_ptg(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut arquivos = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("ptg") {
            arquivos.push(path);
        }
    }
    arquivos.sort();
    Ok(arquivos)
}

/// Computes the `.mjs` filename matching a `.ptg` source file.
pub fn nome_saida_js(caminho_ptg: &Path) -> String {
    let stem = caminho_ptg
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("programa");
    format!("{stem}.mjs")
}

/// Scaffolds a new bilingual project folder with `portugues.toml`, backend, and web examples.
pub fn criar_projeto(dir: &Path, idioma: Idioma) -> Result<(), String> {
    if dir.exists() {
        return Err(format!(
            "A pasta `{}` já existe. Escolha outro nome para evitar sobrescrever arquivos.",
            dir.display()
        ));
    }
    fs::create_dir_all(dir)
        .map_err(|e| format!("Falha ao criar pasta `{}`: {e}", dir.display()))?;

    let nome = dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("meu-projeto");

    let toml = format!(
        "[projeto]\nnome = \"{nome}\"\nidioma = \"{}\"\n\n[destinos]\n# exemplo.ptg = \"web\"\n",
        idioma.codigo()
    );

    let (backend_src, web_src) = match idioma {
        Idioma::Pt => (
            "idioma português\nfunção principal() {\n    constante nome = \"Matheus\"\n    escreva(\"Backend ativo para {nome}!\")\n}\n",
            "idioma português\nfunção principal() {\n    escreva(\"Olá da página web gerada em Português!\")\n}\n",
        ),
        Idioma::En => (
            "language english\nfunction main() {\n    constant name = \"Matheus\"\n    print(\"Backend active for {name}!\")\n}\n",
            "language english\nfunction main() {\n    print(\"Hello from the generated web page!\")\n}\n",
        ),
        Idioma::Es => (
            "idioma español\nfunción principal() {\n    constante nombre = \"Matheus\"\n    escribe(\"Backend activo para {nombre}!\")\n}\n",
            "idioma español\nfunción principal() {\n    escribe(\"¡Hola desde la página web generada!\")\n}\n",
        ),
    };

    fs::write(dir.join("portugues.toml"), toml)
        .map_err(|e| format!("Erro ao gravar portugues.toml: {e}"))?;
    fs::write(dir.join("api.backend.ptg"), backend_src)
        .map_err(|e| format!("Erro ao gravar api.backend.ptg: {e}"))?;
    fs::write(dir.join("loja.web.ptg"), web_src)
        .map_err(|e| format!("Erro ao gravar loja.web.ptg: {e}"))?;

    let exemplos_dir = dir.join("exemplos");
    fs::create_dir_all(&exemplos_dir).map_err(|e| format!("Erro ao criar pasta exemplos/: {e}"))?;

    fs::write(
        exemplos_dir.join("ola.ptg"),
        "idioma português\n// Primeiro programa oficial\nfunção principal() {\n    constante nome = \"Matheus\"\n    escreva(\"Olá, {nome}!\")\n    para número em 1..=5 {\n        escreva(número)\n    }\n    escreva(\"Bem-vindo à linguagem Português!\")\n}\n",
    )
    .map_err(|e| format!("Erro ao gravar exemplos/ola.ptg: {e}"))?;

    fs::write(
        exemplos_dir.join("hello.ptg"),
        "language english\nfunction main() {\n    constant name = \"Matheus\"\n    print(\"Hello, {name}!\")\n    for number in 1..=5 {\n        print(number)\n    }\n}\n",
    )
    .map_err(|e| format!("Erro ao gravar exemplos/hello.ptg: {e}"))?;

    fs::write(
        exemplos_dir.join("hola.ptg"),
        "idioma español\nfunción principal() {\n    constante nombre = \"Matheus\"\n    escribe(\"¡Hola, {nombre}!\")\n    para número en 1..=5 {\n        escribe(número)\n    }\n}\n",
    )
    .map_err(|e| format!("Erro ao gravar exemplos/hola.ptg: {e}"))?;

    fs::write(
        exemplos_dir.join("media.ptg"),
        "idioma português\nfunção calcular_media(notas: Lista<Real>) -> Real {\n    variável soma: Real = 0.0\n    para nota em notas {\n        soma = soma + nota\n    }\n    retorne soma / tamanho(notas)\n}\n\nfunção principal() {\n    constante notas = [8.0, 9.0, 10.0]\n    escreva(calcular_media(notas))\n    escreva(verdadeiro)\n}\n",
    )
    .map_err(|e| format!("Erro ao gravar exemplos/media.ptg: {e}"))?;

    fs::write(
        exemplos_dir.join("erro_tipo.ptg"),
        "idioma português\n// Erro proposital para testar o diagnóstico PTG-0201\nconstante idade: Inteiro = \"23\"\n",
    )
    .map_err(|e| format!("Erro ao gravar exemplos/erro_tipo.ptg: {e}"))?;

    let guia = format!(
        "# Guia Rápido — {nome} (Português v{ver})

## Como o sistema funciona
1. Você escreve seus arquivos `.ptg` em **Português**, **English** ou **Español**.
2. O compilador `ptg` valida léxico, sintaxe e tipos estáticos antes de gerar JavaScript (`.mjs`) + mapa de origem ECMA-426 (`.mjs.map`).
3. O `.ptg` é a **única fonte da verdade**: nunca edite os arquivos em `gerado/`.
4. Destinos automáticos: `*.web.ptg` vai para `gerado/web/` (com `index.html`) e `*.backend.ptg` vai para `gerado/backend/` (Node.js).

## Comandos passo a passo (para cada caso)

### 1. Executar um programa agora
```powershell
ptg executar exemplos/ola.ptg
ptg executar exemplos/media.ptg
ptg run exemplos/hello.ptg
ptg ejecutar exemplos/hola.ptg
```

### 2. Verificar erros sem gerar arquivos (texto ou JSON LSP)
```powershell
ptg verificar exemplos/erro_tipo.ptg
ptg verificar exemplos/erro_tipo.ptg --formato json
```

### 3. Compilar projeto inteiro (backend + web)
```powershell
ptg compilar .
```

### 4. Recompilar automaticamente ao salvar
```powershell
ptg observar .
```

### 5. Traduzir um arquivo entre PT, EN e ES preservando comentários
```powershell
ptg traduzir exemplos/ola.ptg --para es
ptg traduzir exemplos/ola.ptg --para en
```

### 6. Ver ajuda completa a qualquer momento
```powershell
ptg ajuda
```
",
        ver = env!("CARGO_PKG_VERSION")
    );
    fs::write(dir.join("GUIA.md"), guia).map_err(|e| format!("Erro ao gravar GUIA.md: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_portugues_toml_and_overrides_destination() {
        let toml = "[projeto]\nnome = \"loja\"\nidioma = \"es\"\n[destinos]\napp.ptg = \"web\"\n";
        let cfg = parse_toml_minimo(toml).expect("valid toml");
        assert_eq!(cfg.nome.as_deref(), Some("loja"));
        assert_eq!(cfg.idioma_padrao, Idioma::Es);
        assert_eq!(detectar_destino(Path::new("app.ptg"), &cfg), Destino::Web);
        assert_eq!(
            detectar_destino(Path::new("loja.web.ptg"), &cfg),
            Destino::Web
        );
        assert_eq!(
            detectar_destino(Path::new("api.backend.ptg"), &cfg),
            Destino::Backend
        );
        assert_eq!(
            detectar_destino(Path::new("outro.ptg"), &cfg),
            Destino::Backend
        );
    }

    #[test]
    fn invalid_toml_returns_error() {
        assert!(parse_toml_minimo("linha sem igual").is_err());
        assert!(parse_toml_minimo("[projeto]\nidioma = \"fr\"").is_err());
        assert!(parse_toml_minimo("[destinos]\na.ptg = \"mobile\"").is_err());
    }
}
