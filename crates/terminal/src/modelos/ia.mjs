// Aprendizado de máquina da linguagem Português, sem nenhum pacote.
// Floresta de decisão, conta linear, grupos (k-means) e busca por palavras.
// Tudo usa sorteio com semente fixa: o mesmo dado sempre dá o mesmo resultado.
import { tabela, vazio } from "./dados.mjs";

const ARVORES = 60;
const FUNDO = 12;
const LINHAS = 20_000;
const COLUNAS = 200;
const CATEGORIAS = 50;
const AMOSTRA = 2_000;

/** Sorteio com semente (mulberry32). */
function sorteio(semente) {
  return () => {
    semente = (semente + 0x6d2b79f5) | 0;
    let t = Math.imul(semente ^ (semente >>> 15), 1 | semente);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
function embaralhar(lista, sortear) {
  const l = [...lista];
  for (let i = l.length - 1; i > 0; i--) {
    const j = Math.floor(sortear() * (i + 1));
    [l[i], l[j]] = [l[j], l[i]];
  }
  return l;
}
const media = (l) => l.reduce((a, b) => a + b, 0) / l.length;
const curto = (n) => (Number.isFinite(n) ? Number(n.toPrecision(10)) : n);
/** Uma previsão é aproximada: 2 casas bastam, ou 4 algarismos se for menor que 1. */
const arredondar = (v) => (typeof v !== "number" ? v : Math.abs(v) >= 1 ? Math.round(v * 100) / 100 : Number(v.toPrecision(4)));

// ---- Colunas viram números. As regras são aprendidas só com as linhas de treino.

function aprenderColunas(linhas) {
  return linhas[0].map((_, c) => {
    const cheios = linhas.map((l) => l[c]).filter((v) => !vazio(v));
    if (cheios.every((v) => typeof v === "number")) {
      const m = cheios.length ? media(cheios) : 0;
      return { media: m, desvio: Math.sqrt(cheios.length ? media(cheios.map((v) => (v - m) ** 2)) : 0) || 1 };
    }
    const vezes = new Map();
    for (const l of linhas) vezes.set(String(l[c]), (vezes.get(String(l[c])) ?? 0) + 1);
    return { opcoes: [...vezes].sort((a, b) => b[1] - a[1]).slice(0, CATEGORIAS).map(([v]) => v) };
  });
}
const emNumeros = (colunas, linha) =>
  colunas.flatMap((c, i) => {
    if (c.opcoes) return c.opcoes.map((o) => (String(linha[i]) === o ? 1 : 0));
    return [typeof linha[i] === "number" ? (linha[i] - c.media) / c.desvio : 0];
  });

// ---- Árvore de decisão: cada pergunta separa as respostas o melhor possível

/** Soma da mistura dos dois lados. Classe: Gini. Número: erro ao quadrado. */
function melhorCorte(X, y, quais, coluna, classes) {
  const ordem = quais.toSorted((a, b) => X[a][coluna] - X[b][coluna]);
  const n = ordem.length;
  let melhor = null;
  const testar = (i, erro) => {
    const a = X[ordem[i]][coluna], b = X[ordem[i + 1]][coluna];
    if (a < b && (!melhor || erro < melhor.erro)) melhor = { erro, coluna, corte: (a + b) / 2 };
  };
  if (classes) {
    const esq = new Array(classes).fill(0), dir = new Array(classes).fill(0);
    for (const i of ordem) dir[y[i]]++;
    let qe = 0, qd = dir.reduce((s, v) => s + v * v, 0);
    for (let i = 0; i < n - 1; i++) {
      const k = y[ordem[i]];
      qe += 2 * esq[k]++ + 1;
      qd -= 2 * dir[k]-- - 1;
      testar(i, n - qe / (i + 1) - qd / (n - i - 1));
    }
  } else {
    let total = 0, se = 0;
    for (const i of ordem) total += y[i];
    for (let i = 0; i < n - 1; i++) {
      se += y[ordem[i]];
      testar(i, -(se * se) / (i + 1) - (total - se) ** 2 / (n - i - 1));
    }
  }
  return melhor;
}

function plantar(X, y, quais, classes, porVez, sortear, nivel = 0) {
  const igual = quais.every((i) => y[i] === y[quais[0]]);
  let corte = null;
  if (!igual && nivel < FUNDO) {
    const colunas = embaralhar(X[0].keys(), sortear);
    // Se as colunas sorteadas não separam nada, tenta as outras.
    for (let i = 0; i < colunas.length && (i < porVez || !corte); i++) {
      const c = melhorCorte(X, y, quais, colunas[i], classes);
      if (c && (!corte || c.erro < corte.erro)) corte = c;
    }
  }
  if (!corte) {
    if (!classes) return { v: curto(media(quais.map((i) => y[i]))) };
    const p = {};
    for (const i of quais) p[y[i]] = (p[y[i]] ?? 0) + 1 / quais.length;
    return { p };
  }
  const { coluna: c, corte: t } = corte;
  const descer = (lado) => plantar(X, y, lado, classes, porVez, sortear, nivel + 1);
  return { c, t, a: descer(quais.filter((i) => X[i][c] <= t)), b: descer(quais.filter((i) => X[i][c] > t)) };
}

function floresta(X, y, classes, quantas) {
  const sortear = sorteio(7);
  const n = X.length, todas = [...X.keys()], largura = X[0].length;
  // Com poucas linhas, sortear parte delas perderia informação.
  if (n < 30) return [plantar(X, y, todas, classes, largura, sortear)];
  const porVez = classes ? Math.max(1, Math.round(Math.sqrt(largura))) : largura;
  return Array.from({ length: quantas }, () => {
    const saco = Array.from({ length: Math.min(n, AMOSTRA) }, () => Math.floor(sortear() * n));
    return plantar(X, y, saco, classes, porVez, sortear);
  });
}
const folha = (no, x) => {
  while (no.a) no = x[no.c] <= no.t ? no.a : no.b;
  return no;
};

// ---- Conta linear: resposta = base + peso × coluna (mínimos quadrados)

function linear(X, y) {
  const p = X[0].length + 1;
  const m = Array.from({ length: p }, () => new Array(p + 1).fill(0));
  X.forEach((x, k) => {
    const l = [1, ...x];
    for (let i = 0; i < p; i++) {
      if (l[i] === 0) continue;
      for (let j = 0; j < p; j++) m[i][j] += l[i] * l[j];
      m[i][p] += l[i] * y[k];
    }
  });
  const pesos = new Array(p).fill(0), donos = [];
  for (let c = 0, l = 0; c < p && l < p; c++) {
    let maior = l;
    for (let i = l + 1; i < p; i++) if (Math.abs(m[i][c]) > Math.abs(m[maior][c])) maior = i;
    if (Math.abs(m[maior][c]) < 1e-9 * X.length) continue; // Coluna repetida: não ajuda.
    [m[l], m[maior]] = [m[maior], m[l]];
    for (let i = 0; i < p; i++) {
      if (i === l) continue;
      const f = m[i][c] / m[l][c];
      if (f) for (let j = c; j <= p; j++) m[i][j] -= f * m[l][j];
    }
    donos.push([l++, c]);
  }
  for (const [l, c] of donos) pesos[c] = m[l][p] / m[l][c];
  return pesos;
}

// ---- Modelo: um objeto simples, que `guarde` consegue guardar

function ajustar(linhas, respostas, classes, jeito, quantas = ARVORES) {
  const colunas = aprenderColunas(linhas);
  const X = linhas.map((l) => emNumeros(colunas, l));
  if (jeito === "linear") return { colunas, pesos: linear(X, respostas) };
  const y = classes ? respostas.map((r) => classes.findIndex((c) => c === r)) : respostas;
  return { colunas, arvores: floresta(X, y, classes?.length ?? 0, quantas) };
}

function prever(m, classes, linha) {
  const x = emNumeros(m.colunas, linha);
  if (m.pesos) return curto(x.reduce((s, v, i) => s + v * m.pesos[i + 1], m.pesos[0]));
  const folhas = m.arvores.map((a) => folha(a, x));
  if (!classes) return curto(media(folhas.map((f) => f.v)));
  const votos = classes.map((_, k) => folhas.reduce((s, f) => s + (f.p[k] ?? 0), 0));
  return classes[votos.indexOf(Math.max(...votos))];
}

/** Separa 1 linha em cada 5 para a prova, com todas as classes nos dois lados. */
function separar(respostas, classes, sortear, partes = 5) {
  const grupos = classes ? classes.map((c) => [...respostas.keys()].filter((i) => respostas[i] === c)) : [[...respostas.keys()]];
  const parte = new Array(respostas.length);
  let vez = 0;
  for (const g of grupos) for (const i of embaralhar(g, sortear)) parte[i] = vez++ % partes;
  return parte;
}
const errou = (m, linhas, respostas) => media(linhas.map((l, i) => (prever(m, null, l) - respostas[i]) ** 2));

/** Números: testa a conta linear e a floresta, só com as linhas de treino, e fica com a melhor. */
function escolher(linhas, respostas) {
  if (linhas.length < 4) return "linear";
  const partes = Math.min(5, linhas.length);
  const parte = separar(respostas, null, sorteio(11), partes);
  const erro = { linear: 0, floresta: 0 };
  for (let p = 0; p < partes; p++) {
    const treino = [...parte.keys()].filter((i) => parte[i] !== p), prova = [...parte.keys()].filter((i) => parte[i] === p);
    const pegar = (l, quais) => quais.map((i) => l[i]);
    for (const jeito of Object.keys(erro)) {
      const m = ajustar(pegar(linhas, treino), pegar(respostas, treino), null, jeito, 10);
      erro[jeito] += errou(m, pegar(linhas, prova), pegar(respostas, prova)) * prova.length;
    }
  }
  return erro.linear <= erro.floresta ? "linear" : "floresta";
}

function nota(m, classes, linhas, respostas) {
  if (classes) return media(linhas.map((l, i) => (prever(m, classes, l) === respostas[i] ? 100 : 0)));
  const centro = media(respostas), total = media(respostas.map((r) => (r - centro) ** 2)), erro = errou(m, linhas, respostas);
  return total === 0 ? (erro < 1e-9 ? 100 : 0) : Math.max(0, 100 * (1 - erro / total));
}

// ---- Tabela em texto (CSV)

const NUMERO = /^-?(0|[1-9]\d*)(\.\d+)?$/;
/** Lê CSV com vírgula, ponto e vírgula ou tabulação. A primeira linha é o título das colunas. */
export function lerTabela(texto) {
  const primeira = texto.replace(/^\uFEFF/, "").split(/\r?\n/, 1)[0].replace(/"[^"]*"/g, "");
  const separador = [";", "\t", ","].find((s) => primeira.includes(s)) ?? ",";
  const linhas = [];
  let linha = [], campo = "", aspas = false, citado = false;
  const valor = () => {
    const v = citado ? campo : campo.trim();
    const n = separador === ";" ? v.replace(/^(-?\d+),(\d+)$/, "$1.$2") : v;
    linha.push(!citado && NUMERO.test(n) && Math.abs(Number(n)) <= Number.MAX_SAFE_INTEGER ? Number(n) : v);
    campo = "";
    citado = false;
  };
  const fechar = () => {
    valor();
    if (linha.length > 1 || linha[0] !== "") linhas.push(linha);
    linha = [];
  };
  const t = texto.replace(/^\uFEFF/, "");
  for (let i = 0; i < t.length; i++) {
    const c = t[i];
    if (aspas) {
      if (c !== '"') campo += c;
      else if (t[i + 1] === '"') { campo += '"'; i++; }
      else aspas = false;
    } else if (c === '"' && campo.trim() === "") { campo = ""; aspas = citado = true; }
    else if (c === separador) valor();
    else if (c === "\n") fechar();
    else if (c !== "\r") campo += c;
  }
  if (campo !== "" || linha.length) fechar();
  const [titulos = [], ...resto] = linhas;
  return tabela(resto, titulos);
}

// ---- Busca por palavras: palavras raras valem mais (TF-IDF)

const palavras = (t) => (t.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase().match(/[\p{L}\p{N}]+/gu) ?? []).filter((p) => p.length > 1).map((p) => p.slice(0, 6));
export function parecidos(pergunta, textos) {
  const docs = textos.map(palavras);
  const em = new Map();
  for (const d of docs) for (const p of new Set(d)) em.set(p, (em.get(p) ?? 0) + 1);
  const vetor = (l) => {
    const v = new Map();
    for (const p of l) if (em.has(p)) v.set(p, (v.get(p) ?? 0) + Math.log(1 + docs.length / em.get(p)));
    const tamanho = Math.hypot(...v.values()) || 1;
    return new Map([...v].map(([p, n]) => [p, n / tamanho]));
  };
  const q = vetor(palavras(pergunta));
  return docs.map((d) => [...vetor(d)].reduce((s, [p, n]) => s + n * (q.get(p) ?? 0), 0));
}
/** Os textos com maior nota, do mais parecido ao menos parecido. */
export const melhores = (textos, notas, quantos) =>
  [...textos.keys()].filter((i) => notas[i] > 0).sort((a, b) => notas[b] - notas[a]).slice(0, quantos).map((i) => textos[i]);

/** Liga as funções à linguagem, com as mensagens de erro dela. */
export function criarIa(falhar) {
  const simples = (v) => ["number", "string", "boolean"].includes(typeof v);
  const conferir = (dados, linha, minimo) => {
    if (!Array.isArray(dados) || !dados.length || !dados.every(Array.isArray)) falhar("tabela", linha);
    const n = dados[0].length;
    const ruim = dados.findIndex((l) => l.length !== n || !l.every(simples));
    if (ruim >= 0) falhar("linhas", linha, ruim, n);
    if (n < minimo) falhar("tabela", linha);
    if (dados.length > LINHAS || n > COLUNAS) falhar("enorme", linha, LINHAS, COLUNAS);
    return dados;
  };
  const conferirModelo = (m, linha) => (m?.tipo === "modelo" ? m : falhar("modelo", linha));
  return {
    treine: (dados, linha) => {
      const validas = conferir(dados, linha, 2).filter((l) => !vazio(l.at(-1)));
      if (validas.length < 2) falhar("tabela", linha);
      const linhas = validas.map((l) => l.slice(0, -1));
      let respostas = validas.map((l) => l.at(-1));
      const numeros = respostas.every((r) => typeof r === "number");
      if (!numeros && new Set(respostas.map((r) => typeof r)).size > 1) respostas = respostas.map(String);
      const classes = numeros ? null : [...new Set(respostas)];
      let acerto = null;
      if (linhas.length >= 10) {
        // A prova usa linhas que o modelo nunca viu. Depois ele treina de novo com todas.
        const parte = separar(respostas, classes, sorteio(3));
        const so = (l, prova) => l.filter((_, i) => (parte[i] === 0) === prova);
        const [xt, yt] = [so(linhas, false), so(respostas, false)];
        const m = ajustar(xt, yt, classes, classes ? "floresta" : escolher(xt, yt));
        acerto = Math.round(nota(m, classes, so(linhas, true), so(respostas, true)) * 10) / 10;
      }
      const jeito = classes ? "floresta" : escolher(linhas, respostas);
      return { tipo: "modelo", linhas: linhas.length, entradas: linhas[0].length, classes, acerto, ...ajustar(linhas, respostas, classes, jeito) };
    },
    preveja: (modelo, dados, linha) => {
      const m = conferirModelo(modelo, linha);
      if (!Array.isArray(dados)) falhar("entradas", linha, m.entradas, 1);
      const uma = (l) => (l.length === m.entradas && l.every(simples) ? arredondar(prever(m, m.classes, l)) : falhar("entradas", linha, m.entradas, l.length));
      return dados.length && dados.every(Array.isArray) ? dados.map(uma) : uma(dados);
    },
    acerto: (modelo, linha) => conferirModelo(modelo, linha).acerto ?? falhar("prova", linha),
    agrupe: (dados, k, linha) => {
      conferir(dados, linha, 1);
      if (!Number.isInteger(k) || k < 1 || k > dados.length) falhar("grupos", linha, dados.length);
      const colunas = aprenderColunas(dados), X = dados.map((l) => emNumeros(colunas, l)), sortear = sorteio(5);
      const longe = (a, b) => a.reduce((s, v, i) => s + (v - b[i]) ** 2, 0);
      const perto = (x, centros) => centros.reduce((m, c, i) => { const d = longe(x, c); return d < m.d ? { d, i } : m; }, { d: Infinity, i: 0 });
      let melhor = null;
      for (let vez = 0; vez < 10; vez++) {
        // k-means++: os primeiros centros começam longe uns dos outros.
        let centros = [X[Math.floor(sortear() * X.length)]];
        while (centros.length < k) {
          const d = X.map((x) => perto(x, centros).d);
          let r = sortear() * d.reduce((a, b) => a + b, 0);
          const i = d.findIndex((v) => (r -= v) < 0);
          centros.push(X[i < 0 ? centros.length : i]);
        }
        let donos = [], antes = "";
        for (let passo = 0; passo < 100; passo++) {
          donos = X.map((x) => perto(x, centros).i);
          if (donos.join() === antes) break;
          antes = donos.join();
          centros = centros.map((c, g) => {
            const meus = X.filter((_, i) => donos[i] === g);
            return meus.length ? c.map((_, j) => media(meus.map((x) => x[j]))) : c;
          });
        }
        const soma = X.reduce((s, x) => s + perto(x, centros).d, 0);
        if (!melhor || soma < melhor.soma - 1e-12) melhor = { soma, donos };
      }
      const numeros = new Map();
      return melhor.donos.map((d) => numeros.get(d) ?? (numeros.set(d, numeros.size + 1), numeros.size));
    },
    encontre: (pergunta, textos, linha) => {
      if (!Array.isArray(textos) || !textos.every((t) => typeof t === "string")) falhar("textos", linha);
      return melhores(textos, parecidos(String(pergunta), textos), 3);
    },
  };
}
