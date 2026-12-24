// Escolhe a IA e protege os dados. Sem ajuste nenhum, a conversa fica neste computador.
// IA_SERVICO decide para onde os textos vão. Nada sai sem essa escolha.
import { spawn } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parseEnv } from "node:util";

const ENV = resolve(fileURLToPath(new URL("../../", import.meta.url)), ".env");
const ESPERA = 180_000;

/** Serviços com chave, no formato /chat/completions. `corpo` vai em todo pedido. */
const SERVICOS = {
  openrouter: { base: "https://openrouter.ai/api/v1", corpo: { provider: { data_collection: "deny", zdr: true } } },
  opencode: { base: "https://opencode.ai/inference/openai/v1" },
  openai: { base: "https://api.openai.com/v1" },
  claude: { base: "https://api.anthropic.com/v1" },
  gemini: { base: "https://generativelanguage.googleapis.com/v1beta/openai" },
};

/** Programas oficiais que usam a assinatura da pessoa. Rodam sem ferramentas e em uma pasta vazia. */
const PROGRAMAS = {
  "assinatura-opencode": {
    nome: "OpenCode", comando: "opencode", entrar: "opencode auth login",
    args: (modelo) => ["run", "--standalone", "--format", "default", "--title", "ptg", "--archived", ...(modelo ? ["-m", modelo] : [])],
    // Proíbe ler arquivos, usar o terminal e abrir páginas.
    arquivos: { "opencode.jsonc": JSON.stringify({ $schema: "https://opencode.ai/config.json", permissions: [{ action: "*", resource: "*", effect: "deny" }] }) },
  },
  "assinatura-codex": {
    nome: "Codex", comando: "codex", entrar: "codex login",
    args: (modelo) => ["exec", "-s", "read-only", "--ephemeral", "--skip-git-repo-check", "--ignore-user-config", "--ignore-rules", "--color", "never",
      ...["shell_tool", "unified_exec", "apps", "plugins", "multi_agent", "image_generation", "browser_use", "computer_use"].flatMap((r) => ["--disable", r]),
      "-c", "web_search=disabled", ...(modelo ? ["-m", modelo] : []), "-"],
    arquivos: {},
  },
};

const NESTE_COMPUTADOR = /^(localhost|127(\.\d{1,3}){3}|\[::1\]|host\.docker\.internal)$/;
/** Modelos do Ollama que rodam na internet, como `gpt-oss:120b-cloud`. */
const NA_NUVEM = /[:-]cloud$/i;

let doEnv;
export function ajuste(nome) {
  if (!doEnv) {
    doEnv = existsSync(ENV) ? parseEnv(readFileSync(ENV, "utf8")) : {};
    for (const [n, v] of Object.entries(doEnv)) process.env[n] ??= v;
  }
  return process.env[nome]?.trim() ?? "";
}

/** Os outros programas não recebem as senhas do projeto. */
export function semSenhas() {
  const env = { ...process.env };
  for (const n of [...Object.keys(doEnv ?? {}), "IA_CHAVE", "WEBHOOK_SEGREDO"]) if (n.toUpperCase() !== "PATH") delete env[n];
  return env;
}

/** Fecha um programa e os que ele abriu. Fora do Windows, ele precisa ter sido aberto com `detached`. */
export function fechar(filho) {
  if (process.platform === "win32") spawn("taskkill", ["/pid", String(filho.pid), "/t", "/f"], { stdio: "ignore", windowsHide: true });
  else try { process.kill(-filho.pid, "SIGKILL"); } catch { /* já fechou */ }
}

function rodar(programa, args, entrada, pasta) {
  // Os argumentos são fixos e o modelo é conferido antes: a pergunta nunca passa pelo cmd.exe.
  const [comando, inicio] = process.platform === "win32" ? ["cmd.exe", ["/d", "/c", programa]] : [programa, []];
  return new Promise((pronto) => {
    const filho = spawn(comando, [...inicio, ...args], { cwd: pasta, env: semSenhas(), windowsHide: true, detached: process.platform !== "win32" });
    let saida = "", erros = "", demorou = false;
    const relogio = setTimeout(() => {
      demorou = true;
      fechar(filho);
    }, ESPERA);
    filho.stdout.setEncoding("utf8").on("data", (d) => (saida += d));
    filho.stderr.setEncoding("utf8").on("data", (d) => (erros += d));
    filho.stdin.on("error", () => {});
    filho.on("error", (e) => { clearTimeout(relogio); pronto({ falta: e.code === "ENOENT", codigo: 1, saida, erros: e.message }); });
    filho.on("close", (codigo) => { clearTimeout(relogio); pronto({ demorou, codigo, saida, erros }); });
    filho.stdin.end(entrada);
  });
}

const existe = (comando) => (process.env.PATH ?? process.env.Path ?? "").split(process.platform === "win32" ? ";" : ":")
  .some((p) => p && (process.platform === "win32" ? [".exe", ".cmd"] : [""]).some((fim) => existsSync(join(p, comando + fim))));

export function criarConexao(nucleo) {
  const { falhar } = nucleo;

  function destino(linha) {
    const servico = ajuste("IA_SERVICO").toLowerCase() || "local";
    if (Object.hasOwn(PROGRAMAS, servico)) return { servico, programa: PROGRAMAS[servico] };
    if (Object.hasOwn(SERVICOS, servico)) {
      if (!ajuste("IA_CHAVE")) falhar("semChave", linha, servico);
      return { servico, ...SERVICOS[servico] };
    }
    if (servico !== "local" && servico !== "outro") falhar("servico", linha, servico);
    const base = (ajuste("IA_ENDERECO") || "http://localhost:11434/v1").replace(/\/+$/, "");
    let url;
    try { url = new URL(base); } catch { falhar("endereco", linha, base); }
    const aqui = NESTE_COMPUTADOR.test(url.hostname) && /^https?:$/.test(url.protocol);
    if (servico === "local" && !aqui) falhar("fora", linha, url.host);
    if (!aqui && url.protocol !== "https:") falhar("seguro", linha, url.host);
    return { servico, base, local: aqui };
  }

  async function chamar(rota, corpo, linha, para = destino(linha)) {
    const chave = ajuste("IA_CHAVE");
    let r;
    try {
      r = await fetch(para.base + rota, {
        method: corpo ? "POST" : "GET",
        // Um desvio poderia levar a chave para outro lugar.
        redirect: "error",
        headers: { "content-type": "application/json", ...(chave && { authorization: `Bearer ${chave}` }) },
        body: corpo && JSON.stringify({ ...corpo, ...para.corpo }),
        signal: AbortSignal.timeout(ESPERA),
      });
    } catch (e) {
      return falhar(e.name === "TimeoutError" ? "demora" : para.local ? "desligada" : "internet", linha, para.base);
    }
    const dados = await r.json().catch(() => null);
    if (!r.ok || !dados) {
      const e = dados?.error;
      falhar("recusa", linha, r.status, String(e?.message ?? e ?? r.statusText).slice(0, 300));
    }
    return dados;
  }

  function conferir(modelo, para, linha) {
    if (para.servico === "local" && NA_NUVEM.test(modelo)) falhar("nuvem", linha, modelo);
    return modelo;
  }

  async function modelo(linha, para) {
    const escolhido = ajuste("IA_MODELO");
    if (escolhido) return conferir(escolhido, para, linha);
    // Fora daqui, cada modelo tem um preço: a escolha é da pessoa.
    if (!para.local) return falhar("escolha", linha, para.servico);
    const { data } = await chamar("/models", null, linha, para);
    return data?.map((m) => m.id).find((id) => !/embed/i.test(id) && !NA_NUVEM.test(id)) ?? falhar("semModelo", linha);
  }

  async function assinatura({ nome, comando, entrar, args, arquivos }, messages, linha) {
    const escolhido = ajuste("IA_MODELO");
    if (escolhido && !/^[\w./:@#-]{1,200}$/.test(escolhido)) falhar("escolha", linha, nome);
    if (!existe(comando)) falhar("programa", linha, nome, entrar);
    const pasta = mkdtempSync(join(tmpdir(), "ptg-ia-"));
    try {
      for (const [arquivo, texto] of Object.entries(arquivos)) writeFileSync(join(pasta, arquivo), texto);
      const r = await rodar(comando, args(escolhido), messages.map((m) => m.content).join("\n\n"), pasta);
      if (r.falta) falhar("programa", linha, nome, entrar);
      if (r.demorou) falhar("demora", linha);
      if (r.codigo !== 0 || !r.saida.trim()) falhar("recusa", linha, nome, r.erros.trim().slice(-300) || "?");
      return r.saida.trim();
    } finally {
      rmSync(pasta, { recursive: true, force: true, maxRetries: 5, retryDelay: 100 });
    }
  }

  return {
    /** Manda a conversa e devolve o texto da resposta. */
    async conversar(messages, linha) {
      const para = destino(linha);
      if (para.programa) return assinatura(para.programa, messages, linha);
      const r = await chamar("/chat/completions", { model: await modelo(linha, para), messages, stream: false }, linha, para);
      const resposta = r.choices?.[0]?.message?.content;
      return typeof resposta === "string" ? resposta.trim() : falhar("recusa", linha, 200, "?");
    },
    /** Um vetor por texto, ou `null` quando não há modelo de busca. */
    async vetores(input, linha) {
      const model = ajuste("IA_MODELO_BUSCA");
      if (!model) return null;
      const para = destino(linha);
      if (para.programa) return null;
      const { data } = await chamar("/embeddings", { model: conferir(model, para, linha), input }, linha, para);
      return data.toSorted((a, b) => a.index - b.index).map((d) => d.embedding);
    },
  };
}
