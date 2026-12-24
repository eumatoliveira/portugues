// Dados e treino: busca, trata e treina com as mesmas funções que os programas .ptg usam.
import { spawn } from "node:child_process";
import { existsSync, statSync } from "node:fs";
import { basename, dirname, join, relative, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { gravar } from "./oficina.mjs";
import { fontes } from "./projetos.mjs";

const RODAR = join(dirname(fileURLToPath(import.meta.url)), "rodar-dados.mjs");
const ESPERA = 120_000;

/** Faz a conta em outro processo: uma tabela grande não trava o painel. */
function rodar(p, pedido) {
  if (!existsSync(join(p.saida, "src", "runtime", "pontes.mjs"))) throw new Error("Compile o projeto primeiro. Esta tela precisa de um arquivo .ptg que não seja uma página.");
  return new Promise((pronto, falhou) => {
    const filho = spawn(process.execPath, ["--max-old-space-size=2048", RODAR, p.saida], { windowsHide: true, stdio: ["pipe", "pipe", "pipe"], timeout: ESPERA });
    const saida = [];
    let erros = "";
    filho.stdout.on("data", (d) => saida.push(d));
    filho.stderr.on("data", (d) => { erros = (erros + d).slice(-2000); });
    filho.stdin.on("error", () => {});
    filho.on("error", falhou);
    filho.on("close", (codigo, sinal) => {
      if (sinal) return falhou(new Error("A conta demorou mais de 2 minutos e foi parada. Use menos linhas."));
      try {
        const r = JSON.parse(Buffer.concat(saida).toString("utf8"));
        return r.erro ? falhou(new Error(r.erro)) : pronto(r);
      } catch {
        falhou(new Error(`A conta não terminou (código ${codigo}). ${erros.trim().split("\n").at(-1) ?? ""}`.trim()));
      }
    });
    filho.stdin.end(JSON.stringify(pedido));
  });
}

const curto = (p, f) => relative(p.pasta, f).split(sep).join("/");
export const tabelas = (p) => fontes(p.pasta, /\.csv$/).map((f) => ({ nome: curto(p, f), tamanho: statSync(f).size }));
function achar(p, nome) {
  const f = fontes(p.pasta, /\.csv$/).find((x) => curto(p, x) === nome);
  if (!f) throw new Error("Esta tabela não existe mais.");
  return f;
}

// ---- Os passos viram código .ptg

/** Escreve um valor como a linguagem escreve. */
const valor = (v) => (Array.isArray(v) ? `[${v.map(valor).join(" ")}]` : typeof v === "number" ? String(v) : typeof v === "boolean" ? (v ? "verdadeiro" : "falso")
  : `"${String(v).replace(/[\\"{]/g, "\\$&").replaceAll("\n", "\\n").replaceAll("\r", "\\r").replaceAll("\t", "\\t")}"`);
const PASSOS = { trate: 0, complete: 1, filtre: 1, ordene: 2, escolha: 1 };
const simples = (v) => (typeof v === "string" && v.length <= 500) || Number.isFinite(v) || typeof v === "boolean";
function conferir(passos) {
  if (!Array.isArray(passos) || passos.length > 50) throw new Error("São no máximo 50 passos.");
  for (const [funcao, ...resto] of passos) {
    if (!Object.hasOwn(PASSOS, funcao) || resto.length > PASSOS[funcao] || !resto.flat().every(simples)) throw new Error("Passo desconhecido.");
    if (funcao === "escolha" && !(Array.isArray(resto[0]) && resto[0].length)) throw new Error("Escolha pelo menos uma coluna.");
  }
  return passos;
}
function codigo({ nome, passos, colunas, linha }, acerto) {
  const linhas = ["idioma português", "// Feito na tela Dados e treino.", `dados = abra ${valor(nome)}`, ...passos.map(([f, ...resto]) => ["dados =", f, "dados", ...resto.map(valor)].join(" ")), "mostre resuma dados"];
  if (colunas) {
    linhas.push("", `treino = escolha dados ${valor(colunas)}`, "modelo = treine treino");
    if (acerto !== null) linhas.push("escreva acerto modelo");
    linhas.push(`guarde ${valor(`modelo ${basename(nome, ".csv")}`)} modelo`);
    if (linha) linhas.push(`escreva preveja modelo ${valor(linha)}`);
  }
  return `${linhas.join("\n")}\n`;
}

/** Aplica os passos e, com `colunas`, treina. A última de `colunas` é a resposta. */
export async function trabalhar(p, { nome, passos = [], colunas, linha }) {
  const arquivo = achar(p, nome);
  conferir(passos);
  if (colunas && !(Array.isArray(colunas) && colunas.length > 1 && colunas.every(simples))) throw new Error("Marque pelo menos uma coluna de pista.");
  if (linha && !(Array.isArray(linha) && linha.every(simples))) throw new Error("Preencha os valores da previsão.");
  const r = await rodar(p, { operacao: "trabalhar", arquivo, passos, colunas, linha });
  return { ...r, codigo: codigo({ nome, passos, colunas, linha }, r.modelo?.acerto ?? null) };
}

// ---- Buscar conjuntos públicos

/** Procura no Hugging Face. Só as palavras digitadas saem do computador. */
export async function procurar(texto) {
  const busca = String(texto ?? "").trim().slice(0, 100);
  if (!busca) throw new Error("Escreva o que você procura.");
  let r;
  try {
    r = await fetch(`https://huggingface.co/api/datasets?${new URLSearchParams({ search: busca, filter: "modality:tabular", sort: "downloads", limit: "20", full: "true" })}`, { signal: AbortSignal.timeout(20_000) });
  } catch {
    throw new Error("O Hugging Face não respondeu. Confira a internet.");
  }
  if (r.status === 429) throw new Error("Foram buscas demais. Espere 5 minutos.");
  if (!r.ok) throw new Error(`O Hugging Face respondeu com o código ${r.status}.`);
  const marca = (d, nome) => d.tags?.find((t) => t.startsWith(`${nome}:`))?.slice(nome.length + 1) ?? "";
  return { conjuntos: (await r.json()).filter((d) => !d.private && !d.disabled).map((d) => ({
    id: String(d.id), nome: String(d.cardData?.pretty_name || d.id), baixados: Number(d.downloads) || 0,
    licenca: marca(d, "license"), linhas: marca(d, "size_categories"), cadastro: Boolean(d.gated),
    sobre: String(d.description ?? "").replace(/\s+/g, " ").trim().slice(0, 200),
  })) };
}

function nomeLivre(p, pedido) {
  const base = String(pedido).normalize("NFC").replace(/\.(csv|json)$/i, "").replace(/[^\p{L}\p{N}_-]+/gu, "-").replace(/^[-_]+|[-_]+$/g, "").slice(0, 60) || "dados";
  for (let n = 1; ; n++) {
    const nome = `${base}${n > 1 ? `-${n}` : ""}.csv`;
    if (!existsSync(join(p.pasta, nome))) return nome;
  }
}
/** Traz uma tabela para o projeto: um arquivo enviado, um conjunto público ou um endereço https. */
async function importar(p, { nome, texto, origem }) {
  if (origem !== undefined && !/^huggingface:[\w.-]+(\/[\w.-]+)?$|^https:\/\/\S+$/.test(String(origem))) throw new Error("Use um endereço que começa com https.");
  const r = await rodar(p, origem === undefined ? { operacao: "importar", nome: String(nome), texto: String(texto) } : { operacao: "importar", origem: String(origem) });
  const novo = nomeLivre(p, nome || "dados");
  gravar(join(p.pasta, novo), r.csv);
  return { nome: novo, linhas: r.linhas };
}

// ---- Python e R

const LIGADOS = {
  python: ["analise.py", "# `dados` chega como uma tabela do pandas.\ndef principal(dados):\n    return dados.describe()\n"],
  r: ["analise.R", "# `dados` chega como um data.frame.\nprincipal <- function(dados) {\n  summary(dados[sapply(dados, is.numeric)])\n}\n"],
};
export const programas = (p) => rodar(p, { operacao: "programas", pasta: p.pasta });

/** Devolve `mudou: true` quando o projeto precisa ser gerado de novo. */
export async function mudar(p, d) {
  if (d.operacao === "importar") return { mudou: true, ...(await importar(p, d)) };
  let arquivos;
  if (d.operacao === "programa") {
    const nome = String(d.novo ?? "").trim().normalize("NFC").replace(/\.ptg$/, "");
    if (!/^[\p{L}\p{N}_][\p{L}\p{N}_-]{0,59}$/u.test(nome)) throw new Error("Use letras, números, _ ou - no nome.");
    const r = await trabalhar(p, d);
    arquivos = { [`${nome}.ptg`]: r.codigo };
  } else if (d.operacao === "exemplo" && Object.hasOwn(LIGADOS, d.linguagem)) {
    achar(p, d.nome);
    const [nome, texto] = LIGADOS[d.linguagem];
    arquivos = { [nome]: texto, [`analise-${d.linguagem}.ptg`]: `idioma português\ndados = abra ${valor(d.nome)}\nescreva rode "${nome}" dados\n` };
  } else throw new Error("Ação desconhecida.");
  const repetido = Object.keys(arquivos).find((n) => existsSync(join(p.pasta, n)));
  if (repetido) throw new Error(`Já existe um arquivo chamado ${repetido}.`);
  for (const [nome, texto] of Object.entries(arquivos)) gravar(join(p.pasta, nome), texto);
  return { mudou: true, nome: Object.keys(arquivos).at(-1) };
}
