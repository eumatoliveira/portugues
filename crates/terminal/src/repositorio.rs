//! Writes `output/<project>/`: a normal repository, with every file in its place.
//! Grava `output/<projeto>/`: um repositório comum, com cada arquivo no seu lugar.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use compilador::diagnostico::escapar_json;
use compilador::gerador_js::codificar_url;
use compilador::{compilar, interno, Destino, Diagnostico, Idioma, Opcoes};

use crate::projeto::{dividir_nome, Projeto};

/// List of generated files. Files outside it belong to the user and are never deleted.
const REGISTRO: &str = ".ptg-gerados";

/// Result of one `.ptg` file.
#[derive(Debug)]
pub struct Arquivo {
    /// Path relative to the project.
    pub relativo: PathBuf,
    /// Source text, used to show errors.
    pub fonte: String,
    /// Language of the file.
    pub idioma: Idioma,
    /// Where it runs.
    pub destino: Destino,
    /// Errors and warnings.
    pub diagnosticos: Vec<Diagnostico>,
    /// Generated module. `None` when there are errors.
    pub modulo: Option<PathBuf>,
}

/// Result of a whole project.
#[derive(Debug)]
pub struct Resultado {
    /// `output/<project>`.
    pub pasta: PathBuf,
    /// Each `.ptg` file.
    pub arquivos: Vec<Arquivo>,
}

/// Folder of each target inside the repository.
fn pasta_do_destino(d: Destino) -> &'static str {
    match d {
        Destino::Programa => "src/programas",
        Destino::Web => "public",
        Destino::Api => "src/api",
        Destino::Webhook => "src/webhooks",
        Destino::Mcp => "src/mcp",
    }
}

fn barras(p: &Path) -> String {
    p.components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

/// Compiles the project and updates its repository.
pub fn gerar(projeto: &Projeto, saida: Option<&Path>) -> Result<Resultado, String> {
    let base = saida.map_or_else(|| projeto.raiz.join("output"), Path::to_path_buf);
    let pasta = base.join(projeto.apelido());
    let lista = projeto
        .arquivos()
        .map_err(|e| format!("Não foi possível ler `{}`: {e}", projeto.raiz.display()))?;
    if lista.is_empty() {
        return Err(format!(
            "Nenhum arquivo `.ptg` em `{}`.",
            projeto.raiz.display()
        ));
    }

    let anteriores = ler_registro(&pasta);
    let mut r = Repositorio {
        pasta: pasta.clone(),
        gerados: BTreeSet::new(),
    };
    let mut arquivos = Vec::new();
    let mut donos: BTreeMap<String, PathBuf> = BTreeMap::new();
    for relativo in lista {
        arquivos.push(r.compilar(projeto, relativo, &anteriores, &mut donos)?);
    }
    let citado = |nome: &str| {
        let nome = format!("\"{nome}\"");
        arquivos.iter().any(|a| a.fonte.contains(&nome))
    };
    for tabela in projeto.tabelas(citado).unwrap_or_default() {
        r.copiar(&projeto.raiz, &tabela)
            .map_err(|e| format!("Não foi possível copiar `{}`: {e}", tabela.display()))?;
    }
    r.completar(projeto, &arquivos)
        .and_then(|()| r.limpar(&anteriores))
        .map_err(|e| format!("Não foi possível gravar em `{}`: {e}", pasta.display()))?;
    crate::painel::gravar_atalhos(&base)
        .map_err(|e| format!("Não foi possível gravar em `{}`: {e}", base.display()))?;
    Ok(Resultado { pasta, arquivos })
}

/// Reads the list of generated files, ignoring any path that leaves the folder.
fn ler_registro(pasta: &Path) -> BTreeSet<String> {
    fs::read_to_string(pasta.join(REGISTRO))
        .unwrap_or_default()
        .lines()
        .filter(|l| {
            !l.is_empty()
                && Path::new(l)
                    .components()
                    .all(|c| matches!(c, Component::Normal(_)))
        })
        .map(str::to_owned)
        .collect()
}

struct Repositorio {
    pasta: PathBuf,
    gerados: BTreeSet<String>,
}

impl Repositorio {
    /// Writes only when the content changed, so tools that watch files stay quiet.
    fn gravar(&mut self, relativo: &str, texto: &str) -> io::Result<()> {
        self.gerados.insert(relativo.to_owned());
        let destino = self.pasta.join(relativo);
        if fs::read(&destino).is_ok_and(|atual| atual == texto.as_bytes()) {
            return Ok(());
        }
        if let Some(p) = destino.parent() {
            fs::create_dir_all(p)?;
        }
        fs::write(destino, texto)
    }

    /// Copies a table or text used by `abra`. Big files are copied only when they change.
    fn copiar(&mut self, raiz: &Path, relativo: &Path) -> io::Result<()> {
        let nome = format!("tabelas/{}", barras(relativo));
        let (origem, destino) = (raiz.join(relativo), self.pasta.join(&nome));
        self.gerados.insert(nome);
        let novo = fs::metadata(&origem)?;
        if fs::metadata(&destino).is_ok_and(|velho| {
            velho.len() == novo.len()
                && matches!((velho.modified(), novo.modified()), (Ok(v), Ok(n)) if v >= n)
        }) {
            return Ok(());
        }
        if let Some(p) = destino.parent() {
            fs::create_dir_all(p)?;
        }
        fs::write(destino, fs::read(origem)?)
    }

    /// Writes a file that belongs to the user after it is created.
    fn criar_uma_vez(&self, relativo: &str, texto: &str) -> io::Result<()> {
        let destino = self.pasta.join(relativo);
        if destino.exists() {
            return Ok(());
        }
        fs::write(destino, texto)
    }

    fn compilar(
        &mut self,
        projeto: &Projeto,
        relativo: PathBuf,
        anteriores: &BTreeSet<String>,
        donos: &mut BTreeMap<String, PathBuf>,
    ) -> Result<Arquivo, String> {
        let origem = projeto.raiz.join(&relativo);
        let fonte = fs::read_to_string(&origem)
            .map_err(|e| format!("Não foi possível ler `{}`: {e}", relativo.display()))?;
        let destino = projeto.destino(&relativo);
        let nome = relativo
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let base = relativo.with_file_name(dividir_nome(&nome).0);
        let base = format!("{}/{}", pasta_do_destino(destino), barras(&base));
        if let Some(outro) = donos.insert(base.to_lowercase(), relativo.clone()) {
            return Err(format!(
                "`{}` e `{}` geram o mesmo arquivo. Mude o nome de um deles.",
                outro.display(),
                relativo.display()
            ));
        }

        let modulo = format!("{base}.mjs");
        let subir = "../".repeat(base.matches('/').count());
        let runtime = if destino == Destino::Web {
            format!("./{}runtime/pagina.mjs", &subir[3..])
        } else {
            format!("{subir}src/runtime/terminal.mjs")
        };
        let copia = format!("fontes/{}", barras(&relativo));
        let arquivo_js = modulo.rsplit('/').next().unwrap_or(&modulo);
        let mapa = codificar_url(&format!("{subir}{copia}"));
        let opcoes = Opcoes {
            arquivo: &barras(&relativo),
            fonte: &mapa,
            arquivo_js,
            runtime: &runtime,
            destino,
        };
        let gravado = |e: io::Error| format!("Não foi possível gravar `{modulo}`: {e}");
        self.gravar(&copia, &fonte).map_err(gravado)?;
        let (idioma, diagnosticos, pronto) = match compilar(&fonte, &opcoes) {
            Ok(s) => {
                // A name such as `to` cannot exist in English. Then there is no internal copy.
                if let Ok(en) = interno(&fonte) {
                    self.gravar(&format!("interno/{}", barras(&relativo)), &en)
                        .map_err(gravado)?;
                }
                self.gravar(&modulo, &s.codigo.codigo_js)
                    .and_then(|()| self.gravar(&format!("{modulo}.map"), &s.codigo.mapa_fonte))
                    .map_err(gravado)?;
                (s.idioma, s.avisos, true)
            }
            Err((idioma, d)) => {
                // Keeps the last version that worked.
                for antigo in [
                    modulo.clone(),
                    format!("{modulo}.map"),
                    format!("interno/{}", barras(&relativo)),
                ] {
                    if anteriores.contains(&antigo) && self.pasta.join(&antigo).exists() {
                        self.gerados.insert(antigo);
                    }
                }
                (idioma, d, false)
            }
        };
        if destino == Destino::Web && self.gerados.contains(&modulo) {
            let titulo = base.rsplit('/').next().unwrap_or(&base).to_owned();
            let html = pagina(projeto, idioma, &titulo, Some(arquivo_js), "", &subir[3..]);
            self.gravar(&format!("{base}.html"), &html)
                .map_err(gravado)?;
        }
        Ok(Arquivo {
            modulo: pronto.then(|| self.pasta.join(&modulo)),
            relativo,
            fonte,
            idioma,
            destino,
            diagnosticos,
        })
    }

    /// Writes the parts shared by every project: server, look, guide and settings.
    fn completar(&mut self, projeto: &Projeto, arquivos: &[Arquivo]) -> io::Result<()> {
        let tem = |d: Destino| arquivos.iter().any(|a| a.destino == d);
        let nucleo = include_str!("modelos/nucleo.mjs");
        let ia = include_str!("modelos/ia.mjs");
        let dados = include_str!("modelos/dados.mjs");
        self.gravar("src/servidor.mjs", include_str!("modelos/servidor.mjs"))?;
        self.gravar("public/estilo.css", include_str!("modelos/estilo.css"))?;
        if arquivos.iter().any(|a| a.destino != Destino::Web) {
            self.gravar("src/runtime/nucleo.mjs", nucleo)?;
            self.gravar("src/runtime/ia.mjs", ia)?;
            self.gravar("src/runtime/dados.mjs", dados)?;
            self.gravar("src/runtime/pontes.mjs", include_str!("modelos/pontes.mjs"))?;
            self.gravar("src/runtime/ponte.py", include_str!("modelos/ponte.py"))?;
            self.gravar("src/runtime/ponte.R", include_str!("modelos/ponte.R"))?;
            self.gravar(
                "src/runtime/ia-conexao.mjs",
                include_str!("modelos/ia-conexao.mjs"),
            )?;
            self.gravar(
                "src/runtime/ia-servicos.mjs",
                include_str!("modelos/ia-servicos.mjs"),
            )?;
            self.gravar(
                "src/runtime/terminal.mjs",
                include_str!("modelos/terminal.mjs"),
            )?;
        }
        if tem(Destino::Web) {
            self.gravar("public/runtime/nucleo.mjs", nucleo)?;
            self.gravar("public/runtime/ia.mjs", ia)?;
            self.gravar("public/runtime/dados.mjs", dados)?;
            self.gravar(
                "public/runtime/pagina.mjs",
                include_str!("modelos/pagina.mjs"),
            )?;
        }
        if tem(Destino::Mcp) {
            self.gravar(
                "src/servidor-mcp.mjs",
                include_str!("modelos/servidor-mcp.mjs"),
            )?;
            let nome = escapar_json(&projeto.apelido());
            self.gravar(
                ".mcp.json",
                &format!("{{\n  \"mcpServers\": {{\n    {nome}: {{ \"command\": \"node\", \"args\": [\"src/servidor-mcp.mjs\"] }}\n  }}\n}}\n"),
            )?;
        }
        if !self.gerados.contains("public/index.html") {
            let html = pagina_inicial(projeto, arquivos);
            self.gravar("public/index.html", &html)?;
        }
        self.gravar("README.md", &guia(projeto, arquivos))?;

        self.criar_uma_vez(
            "package.json",
            &format!(
                "{{\n  \"name\": {},\n  \"version\": \"1.0.0\",\n  \"private\": true,\n  \"type\": \"module\",\n  \"scripts\": {{\n    \"start\": \"node --disable-warning=ExperimentalWarning src/servidor.mjs\"\n  }},\n  \"engines\": {{ \"node\": \">=22.13\" }},\n  \"dependencies\": {{}}\n}}\n",
                escapar_json(&projeto.apelido())
            ),
        )?;
        self.criar_uma_vez(
            ".env.example",
            "# Copie este arquivo com o nome .env e mude os valores.\nPORTA=4173\n# Senha combinada com quem envia os webhooks.\nWEBHOOK_SEGREDO=\n# IA usada por `pergunte`. Vazio: Ollama neste computador, e nada sai dele.\n# Outros: openrouter, opencode, openai, claude, gemini, outro, assinatura-opencode, assinatura-codex.\nIA_SERVICO=\nIA_MODELO=\nIA_CHAVE=\n# Só para IA_SERVICO vazio ou outro.\nIA_ENDERECO=\n# Modelo que transforma textos em números. Vazio: `encontre` compara as palavras.\nIA_MODELO_BUSCA=\n",
        )?;
        self.criar_uma_vez(".gitignore", "node_modules/\ndados/\n.env\n")?;
        self.criar_uma_vez(".dockerignore", "node_modules\ndados\n.env\n.git\n")?;
        self.criar_uma_vez(
            "Dockerfile",
            "FROM node:24-alpine\nWORKDIR /app\nCOPY package*.json ./\nRUN npm install --omit=dev\nCOPY . .\nRUN mkdir -p dados && chown node:node dados\nUSER node\nENV NODE_ENV=production ENDERECO=0.0.0.0 PORTA=4173\nEXPOSE 4173\nCMD [\"node\", \"--disable-warning=ExperimentalWarning\", \"src/servidor.mjs\"]\n",
        )?;
        self.criar_uma_vez(
            "compose.yaml",
            "services:\n  app:\n    build: .\n    init: true\n    ports: [\"127.0.0.1:${PORTA:-4173}:4173\"]\n    env_file: [{ path: .env, required: false }]\n    environment: { PORTA: 4173, ENDERECO: 0.0.0.0 }\n    volumes: [\"./dados:/app/dados\"]\n",
        )
    }

    /// Deletes files generated before that no longer have a source.
    fn limpar(&self, anteriores: &BTreeSet<String>) -> io::Result<()> {
        for velho in anteriores.difference(&self.gerados) {
            let caminho = self.pasta.join(velho);
            if caminho.is_file() {
                fs::remove_file(&caminho)?;
            }
            // `remove_dir` only removes empty folders.
            for p in caminho.ancestors().skip(1).take_while(|p| *p != self.pasta) {
                if fs::remove_dir(p).is_err() {
                    break;
                }
            }
        }
        let lista: String = self.gerados.iter().map(|g| format!("{g}\n")).collect();
        let registro = self.pasta.join(REGISTRO);
        if fs::read_to_string(&registro).is_ok_and(|a| a == lista) {
            return Ok(());
        }
        fs::write(registro, lista)
    }
}

fn escapar_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn pagina(
    projeto: &Projeto,
    idioma: Idioma,
    titulo: &str,
    script: Option<&str>,
    corpo: &str,
    subir: &str,
) -> String {
    let lang = match idioma {
        Idioma::Pt => "pt-BR",
        Idioma::En => "en",
        Idioma::Es => "es",
    };
    let aparencia: String = projeto
        .config
        .aparencia
        .iter()
        .map(|(c, v)| format!(" data-{c}=\"{v}\""))
        .collect();
    let titulo = escapar_html(titulo);
    let script = script.map_or_else(String::new, |s| {
        format!(
            "    <div id=\"acoes\" class=\"acoes\"></div>\n    <div id=\"perguntas\" class=\"perguntas\"></div>\n    <div id=\"mensagens\" class=\"mensagens\" role=\"log\"></div>\n  </main>\n  <script type=\"module\" src=\"./{}\"></script>\n",
            codificar_url(s)
        )
    });
    let fim = if script.is_empty() { "  </main>\n" } else { "" };
    format!(
        "<!doctype html>\n<html lang=\"{lang}\"{aparencia}>\n<head>\n  <meta charset=\"utf-8\">\n  <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n  <title>{titulo}</title>\n  <link rel=\"icon\" href=\"data:,\">\n  <link rel=\"stylesheet\" href=\"./{subir}estilo.css\">\n</head>\n<body>\n  <main>\n    <h1 id=\"titulo\">{titulo}</h1>\n{corpo}{script}{fim}</body>\n</html>\n"
    )
}

/// Home page with links to everything in the project.
fn pagina_inicial(projeto: &Projeto, arquivos: &[Arquivo]) -> String {
    let t = |pt, en, es| compilador::diagnostico::texto_local(projeto.config.idioma, pt, en, es);
    let mut corpo = String::new();
    for d in Destino::TODOS {
        let itens: Vec<String> = arquivos
            .iter()
            .filter(|a| a.destino == d)
            .map(|a| {
                let base = sem_final(&a.relativo);
                let nome = escapar_html(&base);
                match d {
                    Destino::Web => {
                        format!("<a href=\"./{}.html\">{nome}</a>", codificar_url(&base))
                    }
                    Destino::Programa => format!("<code>node src/programas/{nome}.mjs</code>"),
                    Destino::Api => format!("<code>POST /api/{nome}/…</code>"),
                    Destino::Webhook => format!("<code>POST /webhooks/{nome}/…</code>"),
                    Destino::Mcp => format!("<code>{nome}</code>"),
                }
            })
            .map(|i| format!("      <li class=\"cartao\">{i}</li>\n"))
            .collect();
        if itens.is_empty() {
            continue;
        }
        let titulo = match d {
            Destino::Programa => t("Programas", "Programs", "Programas"),
            Destino::Web => t("Páginas", "Pages", "Páginas"),
            Destino::Api => "API",
            Destino::Webhook => "Webhooks",
            Destino::Mcp => t(
                "Ferramentas para IA (MCP)",
                "AI tools (MCP)",
                "Herramientas para IA (MCP)",
            ),
        };
        corpo.push_str(&format!(
            "    <h2>{titulo}</h2>\n    <ul class=\"lista\">\n{}    </ul>\n",
            itens.concat()
        ));
    }
    pagina(
        projeto,
        projeto.config.idioma,
        &projeto.nome(),
        None,
        &corpo,
        "",
    )
}

/// `pasta/loja.web.ptg` becomes `pasta/loja`.
fn sem_final(relativo: &Path) -> String {
    let nome = relativo
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    barras(&relativo.with_file_name(dividir_nome(&nome).0))
}

/// Step-by-step guide of the generated repository.
fn guia(projeto: &Projeto, arquivos: &[Arquivo]) -> String {
    let t = |pt, en, es| compilador::diagnostico::texto_local(projeto.config.idioma, pt, en, es);
    let mut s = format!("# {}\n\n", projeto.nome().replace(['\r', '\n'], " "));
    s.push_str(t(
        "Este projeto foi escrito na linguagem Português e transformado em JavaScript.\nEdite os arquivos `.ptg` do projeto. Esta pasta é atualizada a cada vez que você salva ou compila.\n\n## Como iniciar\n\n1. Instale o [Node.js](https://nodejs.org) 22.13 ou mais novo.\n2. Abra um terminal nesta pasta.\n3. Ligue o projeto:\n\n   ```sh\n   npm start\n   ```\n\n4. Abra <http://localhost:4173> no navegador.\n5. Para desligar, volte ao terminal e aperte `Ctrl` + `C`.\n",
        "This project was written in the Português language and turned into JavaScript.\nEdit the `.ptg` files of the project. This folder is updated each time you save or build.\n\n## How to start\n\n1. Install [Node.js](https://nodejs.org) 22.13 or newer.\n2. Open a terminal in this folder.\n3. Start the project:\n\n   ```sh\n   npm start\n   ```\n\n4. Open <http://localhost:4173> in the browser.\n5. To stop, go back to the terminal and press `Ctrl` + `C`.\n",
        "Este proyecto fue escrito en el lenguaje Português y convertido en JavaScript.\nEdita los archivos `.ptg` del proyecto. Esta carpeta se actualiza cada vez que guardas o compilas.\n\n## Cómo iniciar\n\n1. Instala [Node.js](https://nodejs.org) 22.13 o más nuevo.\n2. Abre una terminal en esta carpeta.\n3. Enciende el proyecto:\n\n   ```sh\n   npm start\n   ```\n\n4. Abre <http://localhost:4173> en el navegador.\n5. Para apagar, vuelve a la terminal y pulsa `Ctrl` + `C`.\n",
    ));
    s.push_str(t(
        "\n### Com Docker\n\n```sh\ndocker compose up --build\n```\n",
        "\n### With Docker\n\n```sh\ndocker compose up --build\n```\n",
        "\n### Con Docker\n\n```sh\ndocker compose up --build\n```\n",
    ));

    let de = |d: Destino| arquivos.iter().filter(move |a| a.destino == d);
    if de(Destino::Programa).next().is_some() {
        s.push_str(t(
            "\n## Programas\n\nRodam no terminal:\n\n```sh\n",
            "\n## Programs\n\nThey run in the terminal:\n\n```sh\n",
            "\n## Programas\n\nFuncionan en la terminal:\n\n```sh\n",
        ));
        for a in de(Destino::Programa) {
            s.push_str(&format!(
                "node \"src/programas/{}.mjs\"\n",
                sem_final(&a.relativo)
            ));
        }
        s.push_str("```\n");
    }
    if de(Destino::Web).next().is_some() {
        s.push_str(t("\n## Páginas\n\n", "\n## Pages\n\n", "\n## Páginas\n\n"));
        for a in de(Destino::Web) {
            let base = sem_final(&a.relativo);
            s.push_str(&format!(
                "- [{base}](http://localhost:4173/{}.html)\n",
                codificar_url(&base)
            ));
        }
    }
    if de(Destino::Api).next().is_some() {
        s.push_str(t(
            "\n## API\n\nCada função responde em `POST /api/<arquivo>/<função>`. Envie os valores em JSON, com os nomes usados na função. A lista de endereços está em <http://localhost:4173/ptg/estado>.\n",
            "\n## API\n\nEach function answers on `POST /api/<file>/<function>`. Send the values as JSON, with the names used in the function. The list of addresses is at <http://localhost:4173/ptg/estado>.\n",
            "\n## API\n\nCada función responde en `POST /api/<archivo>/<función>`. Envía los valores en JSON, con los nombres usados en la función. La lista de direcciones está en <http://localhost:4173/ptg/estado>.\n",
        ));
    }
    if de(Destino::Webhook).next().is_some() {
        s.push_str(t(
            "\n## Webhooks\n\nEndereço: `POST /webhooks/<arquivo>/<função>`. Copie `.env.example` com o nome `.env` e preencha `WEBHOOK_SEGREDO`. Só são aceitos envios com a assinatura `x-hub-signature-256`, a mesma usada pelo GitHub.\n",
            "\n## Webhooks\n\nAddress: `POST /webhooks/<file>/<function>`. Copy `.env.example` as `.env` and fill in `WEBHOOK_SEGREDO`. Only requests with the `x-hub-signature-256` signature, the same used by GitHub, are accepted.\n",
            "\n## Webhooks\n\nDirección: `POST /webhooks/<archivo>/<función>`. Copia `.env.example` con el nombre `.env` y completa `WEBHOOK_SEGREDO`. Solo se aceptan envíos con la firma `x-hub-signature-256`, la misma que usa GitHub.\n",
        ));
    }
    if de(Destino::Mcp).next().is_some() {
        s.push_str(t(
            "\n## Ferramentas para IA (MCP)\n\nO arquivo `.mcp.json` já descreve o servidor. Em outros assistentes, use o comando `node src/servidor-mcp.mjs`.\n",
            "\n## AI tools (MCP)\n\nThe `.mcp.json` file already describes the server. In other assistants, use the command `node src/servidor-mcp.mjs`.\n",
            "\n## Herramientas para IA (MCP)\n\nEl archivo `.mcp.json` ya describe el servidor. En otros asistentes, usa el comando `node src/servidor-mcp.mjs`.\n",
        ));
    }

    s.push_str(t(
        "\n## Organização\n\n| Pasta | O que tem |\n|---|---|\n",
        "\n## Folders\n\n| Folder | Content |\n|---|---|\n",
        "\n## Organización\n\n| Carpeta | Contenido |\n|---|---|\n",
    ));
    let mut linha = |pasta: &str, texto: &str| s.push_str(&format!("| `{pasta}` | {texto} |\n"));
    linha(
        "fontes/",
        t(
            "Cópia dos arquivos `.ptg` originais",
            "Copy of the original `.ptg` files",
            "Copia de los archivos `.ptg` originales",
        ),
    );
    linha(
        "interno/",
        t(
            "O mesmo programa na forma interna, em inglês. É gerado: não precisa mexer",
            "The same program in the internal form, in English. It is generated: leave it as it is",
            "El mismo programa en la forma interna, en inglés. Se genera solo: no hace falta tocarlo",
        ),
    );
    linha(
        "public/",
        t(
            "Páginas, visual e código do navegador",
            "Pages, look and browser code",
            "Páginas, apariencia y código del navegador",
        ),
    );
    for (d, texto) in [
        (
            Destino::Programa,
            t(
                "Programas do terminal",
                "Terminal programs",
                "Programas de la terminal",
            ),
        ),
        (
            Destino::Api,
            t("Funções da API", "API functions", "Funciones de la API"),
        ),
        (
            Destino::Webhook,
            t(
                "Funções que recebem avisos",
                "Functions that receive events",
                "Funciones que reciben avisos",
            ),
        ),
        (
            Destino::Mcp,
            t(
                "Ferramentas para assistentes de IA",
                "Tools for AI assistants",
                "Herramientas para asistentes de IA",
            ),
        ),
    ] {
        if de(d).next().is_some() {
            linha(&format!("{}/", pasta_do_destino(d)), texto);
        }
    }
    linha(
        "src/servidor.mjs",
        t(
            "Servidor das páginas, da API e dos webhooks",
            "Server for pages, API and webhooks",
            "Servidor de las páginas, la API y los webhooks",
        ),
    );
    linha(
        "dados/",
        t(
            "Banco SQLite, criado quando o projeto usa `guarde`",
            "SQLite database, created when the project uses `save`",
            "Base SQLite, creada cuando el proyecto usa `guarda`",
        ),
    );
    s.push_str(t(
        "\n`package.json`, `.env.example`, `Dockerfile` e `compose.yaml` são criados uma vez e depois são seus. Pacotes e frameworks do npm entram em `package.json`. Os outros arquivos são refeitos a cada compilação.\n",
        "\n`package.json`, `.env.example`, `Dockerfile` and `compose.yaml` are created once and then belong to you. npm packages and frameworks go in `package.json`. The other files are rebuilt each time.\n",
        "\n`package.json`, `.env.example`, `Dockerfile` y `compose.yaml` se crean una vez y después son tuyos. Los paquetes y frameworks de npm van en `package.json`. Los demás archivos se rehacen en cada compilación.\n",
    ));
    s
}
