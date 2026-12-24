// Faz as contas da tela Dados e treino com o motor do projeto. Uso: node rodar-dados.mjs <pasta gerada>
// Recebe o pedido em JSON pela entrada e responde em JSON.
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { basename, join } from "node:path";
import { pathToFileURL } from "node:url";

const motor = (nome) => import(pathToFileURL(join(process.argv[2], "src", "runtime", nome)));
const [{ criarNucleo }, { criarServicos, converter }, { emCsv }, pontes] = await Promise.all(["nucleo.mjs", "ia-servicos.mjs", "dados.mjs", "pontes.mjs"].map(motor));
const $ = criarNucleo("pt", "dados");
const VISTAS = 50;

const OPERACOES = {
  trabalhar({ arquivo, passos, colunas, linha }) {
    let t = converter(readFileSync(arquivo), basename(arquivo));
    passos.forEach(([funcao, ...resto], i) => {
      try {
        t = funcao === "trate" ? $.trate(t, 0) : $[funcao](t, resto[0], ...(["complete", "ordene"].includes(funcao) ? [resto[1]] : []), 0);
      } catch (e) {
        throw new Error(`Passo ${i + 1}, ${funcao}: ${e.message}`);
      }
    });
    const resumo = t.length ? $.resuma(t, undefined, 0) : [];
    const r = { colunas: t.colunas, linhas: t.slice(0, VISTAS), total: t.length, resumo: [resumo.colunas ?? [], ...resumo], contagens: contar(t) };
    if (colunas) {
      const modelo = $.treine($.escolha(t, colunas, 0), 0);
      r.modelo = { linhas: modelo.linhas, classes: modelo.classes?.length ?? null, acerto: modelo.acerto, previsao: linha ? $.preveja(modelo, linha, 0) : undefined };
    }
    return r;
  },
  async importar({ nome, texto, origem }) {
    const t = origem === undefined ? converter(Buffer.from(texto), nome) : await criarServicos($).abra(origem, 0);
    if (!Array.isArray(t) || !t.colunas) throw new Error("Não achamos uma tabela nesse arquivo.");
    if (!t.length) throw new Error("A tabela está vazia.");
    return { csv: `${emCsv(t, false)}\r\n`, linhas: t.length };
  },
  programas({ pasta }) {
    const chamar = (nomes, args) => {
      for (const programa of nomes) {
        const r = spawnSync(programa, args, { encoding: "utf8", windowsHide: true, timeout: 20_000 });
        if (r.status === 0) return { programa, saida: `${r.stdout}${r.stderr}`.trim() };
      }
      return null;
    };
    // O `.venv` fica na pasta do projeto.
    const python = chamar(pontes.pythons(pasta), ["-X", "utf8", "-B", "-c", `import json, sys
from importlib import metadata
achados = {}
for nome in ["numpy", "pandas", "scipy", "statsmodels", "scikit-learn"]:
    try: achados[nome] = metadata.version(nome)
    except metadata.PackageNotFoundError: achados[nome] = None
print(json.dumps({"versao": sys.version.split()[0], "bibliotecas": achados}))`]);
    const r = chamar(pontes.erres(), ["--version"]);
    return { python: python && { programa: python.programa, ...JSON.parse(python.saida) }, r: r && { versao: r.saida.match(/\d+\.\d+\.\d+/)?.[0] ?? "" } };
  },
};

/** Quantas linhas há em cada valor ou em cada faixa de números. */
function contar(t) {
  return t.colunas.map((_, c) => {
    const l = t.map((x) => x[c]).filter((v) => v !== "" && v !== null);
    if (!l.length) return [];
    if (l.every((v) => typeof v === "number") && new Set(l).size > 10) {
      const menor = l.reduce((a, b) => Math.min(a, b)), passo = (l.reduce((a, b) => Math.max(a, b)) - menor) / 8;
      const faixas = Array(8).fill(0);
      for (const v of l) faixas[Math.min(7, Math.floor((v - menor) / passo))] += 1;
      const n = (v) => Number(v.toPrecision(3)).toLocaleString("pt-BR");
      return faixas.map((quantos, i) => [`${n(menor + i * passo)} a ${n(menor + (i + 1) * passo)}`, quantos]);
    }
    const vezes = new Map();
    for (const v of l) vezes.set($.texto(v), (vezes.get($.texto(v)) ?? 0) + 1);
    return [...vezes].sort((a, b) => b[1] - a[1]).slice(0, 10);
  });
}

const partes = [];
for await (const d of process.stdin) partes.push(d);
let resposta;
try {
  const pedido = JSON.parse(Buffer.concat(partes).toString("utf8"));
  resposta = await OPERACOES[pedido.operacao](pedido);
} catch (e) {
  resposta = { erro: e.message };
}
process.stdout.write(JSON.stringify(resposta));
