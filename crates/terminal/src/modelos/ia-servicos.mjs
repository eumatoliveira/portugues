// Parte da IA que lê arquivos e conversa com um modelo de linguagem.
// A escolha da IA fica em ia-conexao.mjs.
import { existsSync, readFileSync, statSync } from "node:fs";
import { extname, isAbsolute, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { deJson, tabela } from "./dados.mjs";
import { criarConexao } from "./ia-conexao.mjs";
import { lerTabela, melhores } from "./ia.mjs";

const RAIZ = fileURLToPath(new URL("../../", import.meta.url));
const TABELAS = resolve(RAIZ, "tabelas");
const MAXIMO = 20 * 1024 * 1024;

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

/** Transforma um arquivo em tabela, ou em lista de parágrafos quando é um .txt. */
export function converter(bytes, nome) {
  const t = decodificar(bytes).replace(/^\uFEFF/, "");
  const fim = extname(nome.split(/[?#]/)[0]).toLowerCase();
  if (fim === ".txt") return t.split(/\r?\n\s*\r?\n/).map((p) => p.trim()).filter(Boolean);
  if (fim === ".json" || (fim !== ".csv" && /^\s*[[{]/.test(t))) {
    const dados = deJson(JSON.parse(t));
    if (dados) return dados;
    throw new Error("JSON?");
  }
  // Um endereço errado costuma devolver uma página.
  if (/^\s*<(!doctype|html)/i.test(t)) throw new Error("HTML");
  return lerTabela(t);
}

/** Até 1000 linhas de um conjunto público do Hugging Face, 100 por vez, tiradas do conjunto todo. */
async function huggingface(dataset) {
  const pedir = async (rota, dados) => JSON.parse((await baixar(`https://datasets-server.huggingface.co/${rota}?${new URLSearchParams(dados)}`)).toString("utf8"));
  const { splits } = await pedir("splits", { dataset });
  const escolhido = splits.find((s) => s.split === "train") ?? splits[0];
  const pagina = (offset) => pedir("rows", { dataset, config: escolhido.config, split: escolhido.split, offset, length: 100 });
  const primeira = await pagina(0);
  const total = primeira.num_rows_total;
  const nomes = primeira.features.map((f) => f.name);
  const paginas = [primeira];
  // As linhas costumam vir em ordem. Só as primeiras poderiam ter uma resposta só.
  const passo = total > 1000 ? (total - 100) / 9 : 100;
  for (let i = 1; i < 10 && i * passo < total; i++) paginas.push(await pagina(Math.floor(i * passo)));
  const rotulos = new Map(primeira.features.filter((f) => f.type?._type === "ClassLabel" && f.type.names).map((f) => [f.name, f.type.names]));
  const valor = (nome, v) => (v === null || v === undefined ? "" : rotulos.has(nome) ? (rotulos.get(nome)[v] ?? v) : typeof v === "object" ? JSON.stringify(v) : v);
  return tabela(paginas.flatMap((p) => p.rows.map(({ row }) => nomes.map((n) => valor(n, row[n])))), nomes);
}

export function criarServicos(nucleo) {
  const { falhar, texto } = nucleo;
  const conexao = criarConexao(nucleo);

  async function encontre(pergunta, textos, linha, quantos = 3) {
    const locais = nucleo.encontre(pergunta, textos, linha);
    const vetores = textos.length ? await conexao.vetores([texto(pergunta), ...textos], linha) : null;
    if (!vetores) return locais;
    const [q, ...v] = vetores;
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
        return converter(bytes, n);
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
      return conexao.conversar(messages, linha);
    },
  };
}
