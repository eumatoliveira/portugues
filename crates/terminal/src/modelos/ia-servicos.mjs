// Parte da IA que lê arquivos e conversa com um modelo de linguagem.
// Fala o formato /chat/completions, aceito por Ollama, llama.cpp, vLLM e OpenAI.
import { existsSync, readFileSync, statSync } from "node:fs";
import { extname, isAbsolute, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { lerTabela, melhores } from "./ia.mjs";

const RAIZ = fileURLToPath(new URL("../../", import.meta.url));
const TABELAS = resolve(RAIZ, "tabelas");
const MAXIMO = 20 * 1024 * 1024;

let pronto = false;
function ajuste(nome, padrao) {
  if (!pronto && existsSync(resolve(RAIZ, ".env"))) process.loadEnvFile(resolve(RAIZ, ".env"));
  pronto = true;
  return process.env[nome]?.trim() || padrao;
}

/** Aceita UTF-8 e o formato antigo do Excel no Windows. */
function decodificar(bytes) {
  try {
    return new TextDecoder("utf-8", { fatal: true }).decode(bytes);
  } catch {
    return new TextDecoder("windows-1252").decode(bytes);
  }
}

async function baixar(endereco) {
  const r = await fetch(endereco, { signal: AbortSignal.timeout(30_000) });
  if (!r.ok) throw new Error(`HTTP ${r.status}`);
  const partes = [];
  let total = 0;
  for await (const p of r.body) {
    total += p.length;
    if (total > MAXIMO) throw new Error("> 20 MB");
    partes.push(p);
  }
  return Buffer.concat(partes);
}

/** Até 1000 linhas de um conjunto público do Hugging Face, 100 por vez. */
async function huggingface(dataset) {
  const pedir = async (rota, dados) => JSON.parse((await baixar(`https://datasets-server.huggingface.co/${rota}?${new URLSearchParams(dados)}`)).toString("utf8"));
  const { splits } = await pedir("splits", { dataset });
  const escolhido = splits.find((s) => s.split === "train") ?? splits[0];
  const linhas = [];
  for (let offset = 0; offset < 1000; offset += 100) {
    const { features, rows, num_rows_total } = await pedir("rows", { dataset, config: escolhido.config, split: escolhido.split, offset, length: 100 });
    for (const { row } of rows) {
      linhas.push(features.map(({ name }) => {
        const v = row[name] ?? "";
        return typeof v === "object" ? JSON.stringify(v) : v;
      }));
    }
    if (offset + 100 >= num_rows_total) break;
  }
  return linhas;
}

export function criarServicos(nucleo) {
  const { falhar, texto } = nucleo;

  async function chamar(rota, corpo, linha) {
    const base = ajuste("IA_ENDERECO", "http://localhost:11434/v1").replace(/\/+$/, "");
    const chave = ajuste("IA_CHAVE", "");
    let r;
    try {
      r = await fetch(base + rota, {
        method: corpo ? "POST" : "GET",
        // Um desvio poderia levar a chave para outro lugar.
        redirect: "error",
        headers: { "content-type": "application/json", ...(chave && { authorization: `Bearer ${chave}` }) },
        body: corpo && JSON.stringify(corpo),
        signal: AbortSignal.timeout(180_000),
      });
    } catch (e) {
      return falhar(e.name === "TimeoutError" ? "demora" : "desligada", linha, base);
    }
    const dados = await r.json().catch(() => null);
    if (!r.ok || !dados) {
      const e = dados?.error;
      falhar("recusa", linha, r.status, String(e?.message ?? e ?? r.statusText).slice(0, 300));
    }
    return dados;
  }

  async function modelo(linha) {
    const escolhido = ajuste("IA_MODELO", "");
    if (escolhido) return escolhido;
    const { data } = await chamar("/models", null, linha);
    return data?.map((m) => m.id).find((id) => !/embed/i.test(id)) ?? falhar("semModelo", linha);
  }

  async function encontre(pergunta, textos, linha, quantos = 3) {
    const locais = nucleo.encontre(pergunta, textos, linha);
    const model = ajuste("IA_MODELO_BUSCA", "");
    if (!model || !textos.length) return locais;
    const { data } = await chamar("/embeddings", { model, input: [texto(pergunta), ...textos] }, linha);
    const [q, ...v] = data.toSorted((a, b) => a.index - b.index).map((d) => d.embedding);
    const cosseno = (a, b) => a.reduce((s, x, i) => s + x * b[i], 0) / (Math.hypot(...a) * Math.hypot(...b) || 1);
    return melhores(textos, v.map((x) => cosseno(q, x)), quantos);
  }

  return {
    abra: async (nome, linha) => {
      const n = texto(nome);
      try {
        if (n.startsWith("huggingface:")) return await huggingface(n.slice(12));
        let bytes;
        if (/^https:\/\//i.test(n)) bytes = await baixar(n);
        else {
          const caminho = resolve(TABELAS, n);
          if (isAbsolute(n) || !caminho.startsWith(TABELAS + sep)) return falhar("caminho", linha, n);
          if (!existsSync(caminho)) return falhar("arquivo", linha, n);
          if (statSync(caminho).size > MAXIMO) throw new Error("> 20 MB");
          bytes = readFileSync(caminho);
        }
        const t = decodificar(bytes);
        const fim = extname(n.split(/[?#]/)[0]).toLowerCase();
        // Texto comum vira uma lista de parágrafos.
        if (fim === ".txt") return t.replace(/^\uFEFF/, "").split(/\r?\n\s*\r?\n/).map((p) => p.trim()).filter(Boolean);
        return lerTabela(t);
      } catch (e) {
        if (e.name === "ErroPtg") throw e;
        return falhar("baixar", linha, n, e.message);
      }
    },
    encontre,
    pergunte: async (pergunta, textos, linha) => {
      const messages = [];
      if (textos !== undefined) {
        const lista = Array.isArray(textos) ? textos.map((t) => texto(t)) : [texto(textos)];
        const base = lista.length > 4 ? await encontre(texto(pergunta), lista, linha, 4) : lista;
        messages.push({ role: "system", content: nucleo.frases.base + base.map((t) => `---\n${t}`).join("\n") });
      }
      messages.push({ role: "user", content: texto(pergunta) });
      const r = await chamar("/chat/completions", { model: await modelo(linha), messages, stream: false }, linha);
      const resposta = r.choices?.[0]?.message?.content;
      return typeof resposta === "string" ? resposta.trim() : falhar("recusa", linha, 200, "?");
    },
  };
}
