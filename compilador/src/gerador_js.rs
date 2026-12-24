//! Deterministic JavaScript ES Module generator with origin comments,
//! ECMA-426 source maps, and safe ECMAScript reserved-word escaping.
//! Gerador determinístico de módulos ES JavaScript com comentários de origem,
//! mapas de origem ECMA-426 e escape seguro de palavras reservadas JS.

use crate::ast::{
    AlvoAtrib, Bloco, Expr, ExprKind, Funcao, Instrucao, InstrucaoKind, Item, OpBinario, OpUnario,
    ParteTexto, Programa, Senao,
};
use crate::diagnostico::escapar_json;
use crate::idioma::{FuncaoNativa, Idioma};
use crate::mapa_fonte::{gerar_mapa_fonte, MapeamentoLinha};
use crate::semantica::{InfoChamada, ResultadoSemantica};

/// Compilation target destination.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Destino {
    /// Node.js backend ES module (stdout output).
    #[default]
    Backend,
    /// Browser ES module with an accessible `index.html` wrapper.
    Web,
}

impl Destino {
    /// Folder name under `gerado/`.
    pub fn pasta(self) -> &'static str {
        match self {
            Destino::Backend => "backend",
            Destino::Web => "web",
        }
    }

    /// Parses a CLI/config destination name.
    pub fn de_texto(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "backend" | "node" | "servidor" => Some(Destino::Backend),
            "web" | "browser" | "navegador" => Some(Destino::Web),
            _ => None,
        }
    }
}

/// Generated output artifacts for a single `.ptg` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodigoGerado {
    /// JavaScript ES module source (`.mjs`).
    pub codigo_js: String,
    /// ECMA-426 Source Map v3 JSON (`.mjs.map`).
    pub mapa_fonte: String,
    /// Runtime helper ES module (`ptg_runtime.mjs`).
    pub runtime_js: String,
    /// Accessible `index.html` shell (present only for `Destino::Web`).
    pub html: Option<String>,
}

/// ECMAScript reserved words (§12.7.2 + strict-mode ES module reserved words).
/// Any user identifier matching one of these receives a `$` suffix in JS.
fn eh_reservada_js(nome: &str) -> bool {
    matches!(
        nome,
        "await"
            | "break"
            | "case"
            | "catch"
            | "class"
            | "const"
            | "continue"
            | "debugger"
            | "default"
            | "delete"
            | "do"
            | "else"
            | "enum"
            | "export"
            | "extends"
            | "false"
            | "finally"
            | "for"
            | "function"
            | "if"
            | "import"
            | "in"
            | "instanceof"
            | "new"
            | "null"
            | "return"
            | "super"
            | "switch"
            | "this"
            | "throw"
            | "true"
            | "try"
            | "typeof"
            | "var"
            | "void"
            | "while"
            | "with"
            | "yield"
            // Strict-mode reserved words (ES modules are always strict)
            | "let"
            | "static"
            | "implements"
            | "interface"
            | "package"
            | "private"
            | "protected"
            | "public"
            | "arguments"
            | "eval"
    )
}

fn escapar_ident_js(nome: &str) -> String {
    if eh_reservada_js(nome) {
        format!("{nome}$")
    } else {
        nome.to_owned()
    }
}

/// Generates ES module JS, ECMA-426 source map, runtime helper, and optional web HTML.
/// Gera o módulo JS, mapa de origem ECMA-426, runtime e HTML opcional para web.
pub fn gerar_js(
    programa: &Programa,
    sem: &ResultadoSemantica,
    arquivo_fonte: &str,
    arquivo_js: &str,
    destino: Destino,
) -> CodigoGerado {
    let mut gen = Gerador {
        idioma: programa.idioma,
        sem,
        arquivo_fonte,
        linhas: Vec::new(),
        mapeamentos: Vec::new(),
        indent: 0,
        contador_tmp: 0,
        usa_principal: false,
    };

    gen.linha(&format!(
        "// GERADO AUTOMATICAMENTE por ptg {} — edite {arquivo_fonte}, não este arquivo.",
        env!("CARGO_PKG_VERSION")
    ));
    gen.linha(&format!(
        "// GENERATED — edit {arquivo_fonte}, not this file."
    ));
    gen.linha("import { __ptg_escreva, __ptg_texto, __ptg_tamanho, __ptg_adicione, __ptg_indice, __ptg_definir_indice } from \"./ptg_runtime.mjs\";");
    gen.linha("");

    for item in &programa.itens {
        match item {
            Item::Funcao(f) => gen.emitir_funcao(f),
            Item::Instrucao(inst) => gen.emitir_instrucao(inst),
        }
    }

    if gen.usa_principal {
        gen.linha("");
        gen.linha("// Ponto de entrada / Entry point");
        gen.linha("principal();");
    }

    gen.linha(&format!("//# sourceMappingURL={arquivo_js}.map"));

    let total_linhas = gen.linhas.len();
    let codigo_js = format!("{}\n", gen.linhas.join("\n"));
    let mapa_fonte = gerar_mapa_fonte(arquivo_js, arquivo_fonte, total_linhas, &gen.mapeamentos);
    let runtime_js = gerar_runtime_js(programa.idioma, destino);
    let html = (destino == Destino::Web)
        .then(|| gerar_html_web(arquivo_fonte, arquivo_js, programa.idioma));

    CodigoGerado {
        codigo_js,
        mapa_fonte,
        runtime_js,
        html,
    }
}

/// Generates the tiny zero-dependency runtime helper module for `backend` or `web`.
pub fn gerar_runtime_js(idioma: Idioma, destino: Destino) -> String {
    let (v_true, v_false) = idioma.booleanos_texto();
    let msg_indice = match idioma {
        Idioma::Pt => "Índice fora dos limites da lista",
        Idioma::En => "List index out of bounds",
        Idioma::Es => "Índice fuera de los límites de la lista",
    };

    let saida_fn = match destino {
        Destino::Backend => "  console.log(__ptg_texto(valor));".to_owned(),
        Destino::Web => concat!(
            "  const texto = __ptg_texto(valor);\n",
            "  if (typeof document !== \"undefined\") {\n",
            "    const alvo = document.getElementById(\"ptg-saida\") || document.body;\n",
            "    const linha = document.createElement(\"div\");\n",
            "    linha.className = \"ptg-linha\";\n",
            "    linha.textContent = texto;\n",
            "    alvo.appendChild(linha);\n",
            "  } else {\n",
            "    console.log(texto);\n",
            "  }",
        )
        .to_owned(),
    };

    format!(
        concat!(
            "// GERADO AUTOMATICAMENTE por ptg {ver} — runtime mínimo ({dest}).\n",
            "export function __ptg_texto(valor) {{\n",
            "  if (typeof valor === \"boolean\") return valor ? {v_true} : {v_false};\n",
            "  if (Array.isArray(valor)) return \"[\" + valor.map(__ptg_texto).join(\", \") + \"]\";\n",
            "  return String(valor);\n",
            "}}\n",
            "export function __ptg_escreva(valor) {{\n",
            "{saida_fn}\n",
            "}}\n",
            "export function __ptg_tamanho(valor) {{\n",
            "  if (Array.isArray(valor)) return valor.length;\n",
            "  return Array.from(String(valor)).length;\n",
            "}}\n",
            "export function __ptg_adicione(lista, item) {{\n",
            "  lista.push(item);\n",
            "}}\n",
            "export function __ptg_indice(lista, i) {{\n",
            "  if (!Number.isInteger(i) || i < 0 || i >= lista.length) {{\n",
            "    throw new RangeError({msg_indice} + \": \" + i + \" (tamanho: \" + lista.length + \")\");\n",
            "  }}\n",
            "  return lista[i];\n",
            "}}\n",
            "export function __ptg_definir_indice(lista, i, valor) {{\n",
            "  if (!Number.isInteger(i) || i < 0 || i >= lista.length) {{\n",
            "    throw new RangeError({msg_indice} + \": \" + i + \" (tamanho: \" + lista.length + \")\");\n",
            "  }}\n",
            "  lista[i] = valor;\n",
            "}}\n",
        ),
        ver = env!("CARGO_PKG_VERSION"),
        dest = destino.pasta(),
        v_true = escapar_json(v_true),
        v_false = escapar_json(v_false),
        msg_indice = escapar_json(msg_indice),
        saida_fn = saida_fn,
    )
}

fn gerar_html_web(arquivo_fonte: &str, arquivo_js: &str, idioma: Idioma) -> String {
    let lang = match idioma {
        Idioma::Pt => "pt-BR",
        Idioma::En => "en",
        Idioma::Es => "es",
    };
    let titulo = escapar_html(arquivo_fonte);
    let aviso = match idioma {
        Idioma::Pt => format!("Saída gerada automaticamente a partir de <code>{titulo}</code>."),
        Idioma::En => format!("Output automatically generated from <code>{titulo}</code>."),
        Idioma::Es => format!("Salida generada automáticamente a partir de <code>{titulo}</code>."),
    };
    format!(
        "<!doctype html>\n<html lang=\"{lang}\">\n<head>\n  <meta charset=\"utf-8\">\n  <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n  <title>Português — {titulo}</title>\n  <style>\n    :root {{ color-scheme: light dark; font-family: system-ui, sans-serif; }}\n    body {{ max-width: 720px; margin: 2rem auto; padding: 0 1.25rem; line-height: 1.6; }}\n    header {{ margin-bottom: 1.5rem; }}\n    #ptg-saida {{ border: 1px solid color-mix(in srgb, currentColor 25%, transparent); border-radius: 10px; padding: 1rem 1.25rem; min-height: 4rem; font-family: ui-monospace, monospace; }}\n    .ptg-linha {{ padding: 0.15rem 0; }}\n  </style>\n</head>\n<body>\n  <header>\n    <h1>Português</h1>\n    <p>{aviso}</p>\n  </header>\n  <main id=\"ptg-saida\" role=\"log\" aria-live=\"polite\"></main>\n  <script type=\"module\" src=\"./{js}\"></script>\n</body>\n</html>\n",
        js = escapar_html(arquivo_js),
    )
}

fn escapar_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

struct Gerador<'a> {
    idioma: Idioma,
    sem: &'a ResultadoSemantica,
    arquivo_fonte: &'a str,
    linhas: Vec<String>,
    mapeamentos: Vec<MapeamentoLinha>,
    indent: usize,
    contador_tmp: usize,
    usa_principal: bool,
}

impl<'a> Gerador<'a> {
    fn pad(&self) -> String {
        "  ".repeat(self.indent)
    }

    fn linha(&mut self, texto: &str) {
        if texto.is_empty() {
            self.linhas.push(String::new());
        } else {
            self.linhas.push(format!("{}{texto}", self.pad()));
        }
    }

    fn linha_mapeada(&mut self, linha_fonte_1based: usize, col_fonte_1based: usize, texto: &str) {
        let idx_gerada = self.linhas.len();
        self.linha(texto);
        self.mapeamentos.push(MapeamentoLinha {
            linha_gerada: idx_gerada,
            linha_fonte: linha_fonte_1based.saturating_sub(1),
            coluna_fonte: col_fonte_1based.saturating_sub(1),
        });
    }

    fn comentar_origem(&mut self, linha_1based: usize, texto_origem: &str) {
        let limpo = texto_origem.replace(['\r', '\n'], " ");
        self.linha(&format!(
            "// {}:{linha_1based} │ {limpo}",
            self.arquivo_fonte
        ));
    }

    fn proximo_tmp(&mut self, prefixo: &str) -> String {
        self.contador_tmp += 1;
        format!("__ptg_{prefixo}_{}", self.contador_tmp)
    }

    fn emitir_funcao(&mut self, f: &Funcao) {
        let nome_js = if f.eh_principal {
            self.usa_principal = true;
            "principal".to_owned()
        } else {
            escapar_ident_js(&f.nome)
        };
        let params: Vec<String> = f.params.iter().map(|p| escapar_ident_js(&p.nome)).collect();
        self.linha_mapeada(
            f.span.inicio.linha,
            f.span.inicio.coluna,
            &format!("function {nome_js}({}) {{", params.join(", ")),
        );
        self.indent += 1;
        self.emitir_bloco_corpo(&f.corpo);
        self.indent -= 1;
        self.linha("}");
    }

    fn emitir_bloco_corpo(&mut self, bloco: &Bloco) {
        for inst in &bloco.instrucoes {
            self.emitir_instrucao(inst);
        }
    }

    fn emitir_instrucao(&mut self, inst: &Instrucao) {
        self.comentar_origem(inst.linha_origem, &inst.texto_origem);
        let l = inst.linha_origem;
        let c = inst.span.inicio.coluna;

        match &inst.kind {
            InstrucaoKind::DeclVar {
                mutavel,
                nome,
                valor,
                ..
            } => {
                let kw = if *mutavel { "let" } else { "const" };
                let expr = self.emitir_expr(valor);
                let id = escapar_ident_js(nome);
                self.linha_mapeada(l, c, &format!("{kw} {id} = {expr};"));
            }
            InstrucaoKind::Atribuicao { alvo, valor } => {
                let val_js = self.emitir_expr(valor);
                match alvo {
                    AlvoAtrib::Ident { nome, .. } => {
                        let id = escapar_ident_js(nome);
                        self.linha_mapeada(l, c, &format!("{id} = {val_js};"));
                    }
                    AlvoAtrib::Indice { nome, indice, .. } => {
                        let id = escapar_ident_js(nome);
                        let idx_js = self.emitir_expr(indice);
                        self.linha_mapeada(
                            l,
                            c,
                            &format!("__ptg_definir_indice({id}, {idx_js}, {val_js});"),
                        );
                    }
                }
            }
            InstrucaoKind::Retorne(Some(e)) => {
                let js = self.emitir_expr(e);
                self.linha_mapeada(l, c, &format!("return {js};"));
            }
            InstrucaoKind::Retorne(None) => self.linha_mapeada(l, c, "return;"),
            InstrucaoKind::Pare => self.linha_mapeada(l, c, "break;"),
            InstrucaoKind::Continue => self.linha_mapeada(l, c, "continue;"),
            InstrucaoKind::Se {
                condicao,
                entao,
                senao,
            } => {
                self.emitir_se(l, c, condicao, entao, senao.as_ref(), false);
            }
            InstrucaoKind::Enquanto { condicao, corpo } => {
                let cond = self.emitir_expr(condicao);
                self.linha_mapeada(l, c, &format!("while ({cond}) {{"));
                self.indent += 1;
                self.emitir_bloco_corpo(corpo);
                self.indent -= 1;
                self.linha("}");
            }
            InstrucaoKind::Para {
                variavel,
                iteravel,
                corpo,
                ..
            } => {
                let var_js = escapar_ident_js(variavel);
                match &iteravel.kind {
                    ExprKind::Intervalo {
                        inicio,
                        fim,
                        inclusivo,
                    } => {
                        let ini_js = self.emitir_expr(inicio);
                        let fim_js = self.emitir_expr(fim);
                        let t_fim = self.proximo_tmp("fim");
                        let cmp = if *inclusivo { "<=" } else { "<" };
                        self.linha_mapeada(l, c, &format!("const {t_fim} = {fim_js};"));
                        self.linha(&format!(
                            "for (let {var_js} = {ini_js}; {var_js} {cmp} {t_fim}; {var_js}++) {{"
                        ));
                    }
                    _ => {
                        let iter_js = self.emitir_expr(iteravel);
                        self.linha_mapeada(l, c, &format!("for (const {var_js} of {iter_js}) {{"));
                    }
                }
                self.indent += 1;
                self.emitir_bloco_corpo(corpo);
                self.indent -= 1;
                self.linha("}");
            }
            InstrucaoKind::Expressao(expr) => {
                let js = self.emitir_expr(expr);
                self.linha_mapeada(l, c, &format!("{js};"));
            }
        }
    }

    fn emitir_se(
        &mut self,
        linha: usize,
        col: usize,
        condicao: &Expr,
        entao: &Bloco,
        senao: Option<&Senao>,
        encadeado: bool,
    ) {
        let cond = self.emitir_expr(condicao);
        let prefixo = if encadeado { "} else if" } else { "if" };
        self.linha_mapeada(linha, col, &format!("{prefixo} ({cond}) {{"));
        self.indent += 1;
        self.emitir_bloco_corpo(entao);
        self.indent -= 1;
        match senao {
            Some(Senao::Bloco(b)) => {
                self.linha("} else {");
                self.indent += 1;
                self.emitir_bloco_corpo(b);
                self.indent -= 1;
                self.linha("}");
            }
            Some(Senao::Se(inst)) => {
                if let InstrucaoKind::Se {
                    condicao: c2,
                    entao: e2,
                    senao: s2,
                } = &inst.kind
                {
                    self.emitir_se(
                        inst.linha_origem,
                        inst.span.inicio.coluna,
                        c2,
                        e2,
                        s2.as_ref(),
                        true,
                    );
                }
            }
            None => self.linha("}"),
        }
    }

    fn emitir_expr(&self, expr: &Expr) -> String {
        match &expr.kind {
            ExprKind::Inteiro(v) => v.to_string(),
            ExprKind::Real(v) => format!("{v:?}"),
            ExprKind::Texto(s) => escapar_json(s),
            ExprKind::TextoInterpolado(partes) => {
                let mut out = String::from("`");
                for p in partes {
                    match p {
                        ParteTexto::Literal(s) => {
                            for ch in s.chars() {
                                match ch {
                                    '\\' => out.push_str("\\\\"),
                                    '`' => out.push_str("\\`"),
                                    '$' => out.push_str("\\$"),
                                    '\n' => out.push_str("\\n"),
                                    '\r' => out.push_str("\\r"),
                                    '\t' => out.push_str("\\t"),
                                    c => out.push(c),
                                }
                            }
                        }
                        ParteTexto::Ident { nome, .. } => {
                            out.push_str(&format!("${{__ptg_texto({})}}", escapar_ident_js(nome)));
                        }
                    }
                }
                out.push('`');
                out
            }
            ExprKind::Logico(b) => {
                if *b {
                    "true".to_owned()
                } else {
                    "false".to_owned()
                }
            }
            ExprKind::Ident(nome) => escapar_ident_js(nome),
            ExprKind::Lista(itens) => {
                let js: Vec<String> = itens.iter().map(|i| self.emitir_expr(i)).collect();
                format!("[{}]", js.join(", "))
            }
            ExprKind::Unario { op, expr: inner } => {
                let op_js = match op {
                    OpUnario::Neg => "-",
                    OpUnario::Nao => "!",
                };
                format!("({op_js}{})", self.emitir_expr(inner))
            }
            ExprKind::Binario { op, esq, dir } => {
                let op_js = match op {
                    OpBinario::Soma => "+",
                    OpBinario::Sub => "-",
                    OpBinario::Mult => "*",
                    OpBinario::Div => "/",
                    OpBinario::Mod => "%",
                    OpBinario::Igual => "===",
                    OpBinario::Diferente => "!==",
                    OpBinario::Menor => "<",
                    OpBinario::MenorIgual => "<=",
                    OpBinario::Maior => ">",
                    OpBinario::MaiorIgual => ">=",
                    OpBinario::E => "&&",
                    OpBinario::Ou => "||",
                };
                format!(
                    "({} {op_js} {})",
                    self.emitir_expr(esq),
                    self.emitir_expr(dir)
                )
            }
            ExprKind::Intervalo { .. } => "[]".to_owned(),
            ExprKind::Chamada { alvo, args } => {
                let args_js: Vec<String> = args.iter().map(|a| self.emitir_expr(a)).collect();
                if let Some(InfoChamada::Nativa(nativa)) = self.sem.chamadas.get(&expr.id) {
                    let fn_js = match nativa {
                        FuncaoNativa::Escreva => "__ptg_escreva",
                        FuncaoNativa::Tamanho => "__ptg_tamanho",
                        FuncaoNativa::Adicione => "__ptg_adicione",
                    };
                    return format!("{fn_js}({})", args_js.join(", "));
                }
                let nome = match &alvo.kind {
                    ExprKind::Ident(n) if n == self.idioma.nome_principal() => {
                        "principal".to_owned()
                    }
                    _ => self.emitir_expr(alvo),
                };
                format!("{nome}({})", args_js.join(", "))
            }
            ExprKind::Indice { alvo, indice } => {
                format!(
                    "__ptg_indice({}, {})",
                    self.emitir_expr(alvo),
                    self.emitir_expr(indice)
                )
            }
        }
    }
}
