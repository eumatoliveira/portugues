// Dados e estatística da linguagem Português, sem nenhum pacote.
// Uma tabela é uma lista de linhas. Os nomes das colunas ficam em `tabela.colunas`.
// Nenhuma função muda a tabela recebida: todas devolvem uma nova.

export const vazio = (v) => v === "" || v === null || v === undefined;
const curto = (n) => (Number.isFinite(n) ? Number(n.toPrecision(12)) : n);
const chave = (t) => String(t).normalize("NFD").replace(/\p{M}/gu, "").toLowerCase().trim();

/** Junta as linhas com os nomes das colunas. Nome vazio ou repetido ganha um número. */
export function tabela(linhas, nomes) {
  const usados = new Set();
  const colunas = nomes.map((n, i) => {
    const base = String(n ?? "").trim() || `coluna ${i + 1}`;
    let nome = base;
    for (let k = 2; usados.has(nome); k++) nome = `${base} ${k}`;
    usados.add(nome);
    return nome;
  });
  return Object.defineProperty(linhas, "colunas", { value: colunas, writable: true, configurable: true });
}
/** Para guardar uma tabela sem perder os nomes das colunas. */
export const empacotar = (v) => (Array.isArray(v) && v.colunas ? { tipo: "tabela", colunas: v.colunas, linhas: v } : v);
export const desempacotar = (v) => (v?.tipo === "tabela" ? tabela(v.linhas, v.colunas) : v);

/** Texto que o Excel leria como conta ganha um ' na frente. */
export function emCsv(t, proteger = true) {
  const celula = (v) => {
    const x = String(v ?? "").replace(proteger && typeof v === "string" ? /^(?=[=+\-@\t\r])/ : /^$/, proteger && typeof v === "string" && /^[=+\-@\t\r]/.test(v) ? "'" : "");
    // Um texto parecido com número leva aspas, para continuar texto.
    return /[",;\n\r]|^\s|\s$/.test(x) || (typeof v === "string" && /^-?\d/.test(v)) ? `"${x.replaceAll('"', '""')}"` : x;
  };
  return [t.colunas ?? (t[0] ?? []).map((_, i) => `coluna ${i + 1}`), ...t].map((l) => l.map(celula).join(",")).join("\r\n");
}

/** Acha a primeira lista de objetos de um JSON e faz dela uma tabela. `{a: {b: 1}}` vira a coluna `a.b`. */
export function deJson(valor) {
  const objeto = (v) => v !== null && typeof v === "object" && !Array.isArray(v);
  const achar = (v, nivel = 0) => {
    if (Array.isArray(v) && v.length && v.every(objeto)) return v;
    if (nivel > 4 || v === null || typeof v !== "object") return null;
    for (const filho of Object.values(v)) { const a = achar(filho, nivel + 1); if (a) return a; }
    return null;
  };
  const lista = achar(valor);
  if (!lista) {
    if (Array.isArray(valor) && valor.length && valor.every(Array.isArray)) return tabela(valor.slice(1).map((l) => l.map((v) => v ?? "")), valor[0]);
    if (Array.isArray(valor)) return valor.map((v) => v ?? "");
    if (objeto(valor)) return deJson([valor]);
    return null;
  }
  const abrir = (o, antes = "") => Object.entries(o).flatMap(([k, v]) => (objeto(v) ? abrir(v, `${antes}${k}.`) : [[antes + k, Array.isArray(v) ? JSON.stringify(v) : (v ?? "")]]));
  const linhas = lista.map((o) => new Map(abrir(o)));
  const nomes = [...new Set(linhas.flatMap((l) => [...l.keys()]))];
  return tabela(linhas.map((l) => nomes.map((n) => l.get(n) ?? "")), nomes);
}

// ---- Estatística

const media = (l) => l.reduce((a, b) => a + b, 0) / l.length;
/** Divide por n - 1, como o pandas e o R. */
const variancia = (l) => { const m = media(l); return l.reduce((s, v) => s + (v - m) ** 2, 0) / (l.length - 1); };
/** Quantil com interpolação linear: tipo 7 do R, padrão do pandas. */
function quantil(l, p) {
  const o = l.toSorted((a, b) => a - b), i = (o.length - 1) * p, k = Math.floor(i);
  return o[k] + (i - k) * ((o[k + 1] ?? o[k]) - o[k]);
}
const maisComum = (l) => {
  const vezes = new Map();
  for (const v of l) vezes.set(v, (vezes.get(v) ?? 0) + 1);
  return [...vezes].reduce((m, x) => (x[1] > m[1] ? x : m))[0];
};
function correlacao(a, b) {
  const ma = media(a), mb = media(b);
  let ab = 0, aa = 0, bb = 0;
  a.forEach((v, i) => { const x = v - ma, y = b[i] - mb; ab += x * y; aa += x * x; bb += y * y; });
  return aa && bb ? Math.max(-1, Math.min(1, ab / Math.sqrt(aa * bb))) : NaN;
}
function logGama(x) {
  const c = [76.18009172947146, -86.50532032941677, 24.01409824083091, -1.231739572450155, 0.1208650973866179e-2, -0.5395239384953e-5];
  const t = x + 5.5;
  return Math.log((2.5066282746310005 * c.reduce((s, v, i) => s + v / (x + 1 + i), 1.000000000190015)) / x) - t + (x + 0.5) * Math.log(t);
}
/** Função beta incompleta, por fração contínua (método de Lentz). */
function beta(x, a, b) {
  if (x <= 0 || x >= 1) return x <= 0 ? 0 : 1;
  if (x > (a + 1) / (a + b + 2)) return 1 - beta(1 - x, b, a);
  const pouco = 1e-300;
  let c = 1, d = 1 - ((a + b) * x) / (a + 1);
  d = 1 / (Math.abs(d) < pouco ? pouco : d);
  let h = d;
  for (let m = 1; m <= 500; m++) {
    for (const n of [(m * (b - m) * x) / ((a + 2 * m - 1) * (a + 2 * m)), (-(a + m) * (a + b + m) * x) / ((a + 2 * m) * (a + 2 * m + 1))]) {
      d = 1 + n * d; d = 1 / (Math.abs(d) < pouco ? pouco : d);
      c = 1 + n / c; if (Math.abs(c) < pouco) c = pouco;
      h *= c * d;
    }
    if (Math.abs(c * d - 1) < 1e-15) break;
  }
  return (Math.exp(logGama(a + b) - logGama(a) - logGama(b) + a * Math.log(x) + b * Math.log(1 - x)) * h) / a;
}
/** Teste t de Welch: não supõe que os dois grupos variam igual. */
export function welch(a, b) {
  const va = variancia(a) / a.length, vb = variancia(b) / b.length;
  if (va + vb === 0) return null;
  const t = (media(a) - media(b)) / Math.sqrt(va + vb);
  const graus = (va + vb) ** 2 / (va ** 2 / (a.length - 1) + vb ** 2 / (b.length - 1));
  return { t, graus, p: beta(graus / (graus + t * t), graus / 2, 0.5) };
}

/** Cada conta e as grafias dela nos três idiomas. */
const CONTAS = {
  soma: ["soma", "sum", "suma"], media: ["média", "mean", "media", "average", "promedio"], mediana: ["mediana", "median"],
  desvio: ["desvio", "deviation", "desviación"], minimo: ["mínimo", "minimum", "min"], maximo: ["máximo", "maximum", "max"],
  quantidade: ["quantidade", "count", "cantidad"], comum: ["mais comum", "most common", "más común"], correlacao: ["correlação", "correlation", "correlación"],
};
const FAZER = {
  soma: (l) => l.reduce((a, b) => a + b, 0), media, mediana: (l) => quantil(l, 0.5), desvio: (l) => Math.sqrt(variancia(l)),
  minimo: (l) => l.reduce((a, b) => Math.min(a, b)), maximo: (l) => l.reduce((a, b) => Math.max(a, b)),
};
const DECRESCENTE = ["decrescente", "descending", "descendente"];

// ---- Limpeza

/** Jeitos comuns de escrever "sem valor". A maior parte é a lista padrão do pandas. */
const SEM_VALOR = new Set(["", "-", "#n/a", "n/a", "na", "null", "nan", "none", "<na>", "#n/d", "n/d"]);
const REAL = /^(?:R\$\s*)?(-?)(\d{1,3}(?:\.\d{3})+|\d+)(?:,(\d+))?$/;
/** `1.234,56` e `R$ 10,00` viram números, só quando a coluna inteira está nesse formato. */
function numerosDaqui(valores) {
  const textos = valores.filter((v) => typeof v === "string" && v !== "");
  if (!textos.length || !textos.some((t) => t.includes(",") || t.startsWith("R$")) || !textos.every((t) => REAL.test(t))) return valores;
  // Um 1.234 já lido como número pode ser mil e tantos: na dúvida, não muda nada.
  if (valores.some((v) => typeof v === "boolean" || (typeof v === "number" && !Number.isInteger(v)))) return valores;
  return valores.map((v) => {
    if (typeof v !== "string" || v === "") return v;
    const [, sinal, inteiro, resto = "0"] = v.match(REAL);
    return Number(`${sinal}${inteiro.replaceAll(".", "")}.${resto}`);
  });
}

/** Liga as funções à linguagem, com as mensagens dela. */
export function criarDados(idioma, frases, falhar) {
  const simples = (v) => v === null || ["number", "string", "boolean"].includes(typeof v);
  const conferir = (t, linha) => {
    if (!Array.isArray(t) || !t.every(Array.isArray) || (!t.length && !t.colunas)) falhar("dados", linha);
    const n = t.colunas?.length ?? t[0].length;
    const ruim = t.findIndex((l) => l.length !== n || !l.every(simples));
    if (ruim >= 0) falhar("linhas", linha, ruim, n);
    return t.colunas?.length === n ? t : tabela([...t], Array.from({ length: n }, (_, i) => `${frases.coluna} ${i + 1}`));
  };
  /** A posição de uma coluna, pelo nome ou pelo número. Acento e maiúscula não importam. */
  const achar = (t, nome, linha) => {
    if (Number.isInteger(nome) && nome >= 0 && nome < t.colunas.length) return nome;
    let i = t.colunas.indexOf(String(nome));
    if (i < 0) {
      const iguais = t.colunas.flatMap((c, k) => (chave(c) === chave(nome) ? [k] : []));
      i = iguais.length === 1 ? iguais[0] : -1;
    }
    // Sem nomes no arquivo, a coluna se chama `coluna 1`. O nome vale nos três idiomas.
    const n = i < 0 && Number(chave(nome).match(/^(?:coluna|column|columna) (\d+)$/)?.[1]) - 1;
    if (n >= 0 && n < t.colunas.length && /^(coluna|column|columna) \d+$/.test(t.colunas[n])) i = n;
    return i >= 0 ? i : falhar("semColuna", linha, nome, t.colunas.slice(0, 12).join(", "));
  };
  const nova = (t, linhas, colunas = t.colunas) => tabela(linhas, colunas);
  const numeros = (valores, nome, linha, minimo = 1) => {
    const l = valores.filter((v) => !vazio(v));
    const ruim = l.find((v) => typeof v !== "number");
    if (ruim !== undefined) falhar("temTexto", linha, nome, ruim);
    return l.length >= minimo ? l : falhar("poucos", linha, minimo);
  };
  const lista = (v, linha) => (Array.isArray(v) && v.every(simples) ? v : falhar("lista", linha, frases.tipos.lista));
  const ordem = (a, b) => (typeof a === "number" && typeof b === "number" ? a - b : typeof a === "number" ? -1 : typeof b === "number" ? 1 : String(a).localeCompare(String(b), idioma));

  return {
    trate: (dados, linha) => {
      const t = conferir(dados, linha);
      const limpas = t.map((l) => l.map((v) => {
        if (typeof v !== "string") return v ?? "";
        const x = v.replace(/\s+/g, " ").trim();
        return SEM_VALOR.has(x.toLowerCase()) ? "" : x;
      }));
      const colunas = t.colunas.map((_, c) => numerosDaqui(limpas.map((l) => l[c])));
      const vistas = new Set();
      return nova(t, limpas.map((_, i) => colunas.map((c) => c[i])).filter((l) => {
        const marca = JSON.stringify(l);
        if (l.every(vazio) || vistas.has(marca)) return false;
        return vistas.add(marca);
      }));
    },
    complete: (dados, nome, valor, linha) => {
      const t = conferir(dados, linha);
      const quais = nome === undefined ? [...t.colunas.keys()] : [achar(t, nome, linha)];
      const por = new Map(quais.map((c) => {
        const cheios = t.map((l) => l[c]).filter((v) => !vazio(v));
        if (valor !== undefined || !cheios.length) return [c, valor ?? ""];
        return [c, cheios.every((v) => typeof v === "number") ? curto(quantil(cheios, 0.5)) : maisComum(cheios)];
      }));
      return nova(t, t.map((l) => l.map((v, c) => (vazio(v) && por.has(c) ? por.get(c) : v))));
    },
    filtre: (dados, condicao, linha) => {
      const t = conferir(dados, linha);
      const texto = String(condicao);
      // Um nome de coluna pode ter um sinal: tenta primeiro os nomes que existem, do maior ao menor.
      const inicio = t.colunas.filter((c) => texto.startsWith(c)).sort((a, b) => b.length - a.length).find((c) => /^\s*(>=|<=|!=|=|>|<)/.test(texto.slice(c.length)));
      const [, nome, sinal, resto] = (inicio === undefined ? texto : `\0${texto.slice(inicio.length)}`).match(/^(.+?)\s*(>=|<=|!=|==?|>|<)\s*(.*)$/s) ?? falhar("condicao", linha);
      const c = achar(t, inicio ?? nome.trim(), linha);
      const alvo = resto.trim();
      const decimal = idioma === "en" ? alvo : alvo.replace(/^(-?\d+),(\d+)$/, "$1.$2");
      const numero = /^-?(\d+\.?\d*|\.\d+)$/.test(decimal) ? Number(decimal) : null;
      if (sinal.startsWith("=") || sinal === "!=") {
        const igual = (v) => (vazio(v) ? alvo === "" : typeof v === "number" ? v === numero : typeof v === "boolean" ? alvo === frases[v ? "sim" : "nao"] : v.trim() === alvo);
        return nova(t, t.filter((l) => igual(l[c]) === (sinal !== "!=")));
      }
      if (alvo === "") falhar("condicao", linha);
      const serve = { ">": (d) => d > 0, "<": (d) => d < 0, ">=": (d) => d >= 0, "<=": (d) => d <= 0 }[sinal];
      if (numero !== null) numeros(t.map((l) => l[c]), t.colunas[c], linha, 0);
      // Uma linha sem valor não é maior nem menor que nada.
      return nova(t, t.filter((l) => !vazio(l[c]) && serve(numero === null ? String(l[c]).localeCompare(alvo, idioma) : l[c] - numero)));
    },
    escolha: (dados, quais, linha) => {
      const t = conferir(dados, linha);
      if (!Array.isArray(quais)) { const c = achar(t, quais, linha); return t.map((l) => l[c]); }
      const cs = quais.map((q) => achar(t, q, linha));
      return cs.length ? nova(t, t.map((l) => cs.map((c) => l[c])), cs.map((c) => t.colunas[c])) : falhar("dados", linha);
    },
    inclua: (dados, nome, valores, linha) => {
      const t = conferir(dados, linha);
      if (Array.isArray(valores) && valores.length !== t.length) falhar("tamanhos", linha, t.length, valores.length);
      const de = (i) => (Array.isArray(valores) ? valores[i] : valores);
      const c = t.colunas.indexOf(String(nome));
      return c < 0 ? nova(t, t.map((l, i) => [...l, de(i)]), [...t.colunas, nome]) : nova(t, t.map((l, i) => l.with(c, de(i))));
    },
    ordene: (dados, nome, sentido, linha) => {
      const t = conferir(dados, linha), c = achar(t, nome, linha);
      if (sentido !== undefined && !DECRESCENTE.includes(chave(sentido))) falhar("sentido", linha);
      const lado = sentido === undefined ? 1 : -1;
      return nova(t, t.toSorted((a, b) => (vazio(a[c]) || vazio(b[c]) ? vazio(a[c]) - vazio(b[c]) : lado * ordem(a[c], b[c]))));
    },
    junte: (dados, outros, nome, linha) => {
      const a = conferir(dados, linha), b = conferir(outros, linha);
      const ca = achar(a, nome, linha), cb = achar(b, nome, linha);
      const por = new Map();
      for (const l of b) {
        if (vazio(l[cb])) continue;
        const k = String(l[cb]).trim();
        // Um valor repetido multiplicaria as linhas sem a pessoa perceber.
        if (por.has(k)) falhar("repetido", linha, k, b.colunas[cb]);
        por.set(k, l);
      }
      const sem = (l) => l.filter((_, c) => c !== cb);
      return nova(a, a.map((l) => { const par = vazio(l[ca]) ? null : por.get(String(l[ca]).trim()); return [...l, ...(par ? sem(par) : sem(b.colunas).map(() => ""))]; }), [...a.colunas, ...sem(b.colunas)]);
    },
    resuma: (dados, nome, linha) => {
      const t = conferir(dados, linha), r = frases.resumo;
      if (nome === undefined) {
        return tabela(t.colunas.map((coluna, c) => {
          const todos = t.map((l) => l[c]), l = todos.filter((v) => !vazio(v));
          const numerica = l.length > 0 && l.every((v) => typeof v === "number");
          const contas = numerica ? [media(l), l.length > 1 ? Math.sqrt(variancia(l)) : "", ...[0, 0.25, 0.5, 0.75, 1].map((p) => quantil(l, p))].map((v) => (v === "" ? v : curto(v))) : Array(7).fill("");
          return [coluna, frases.tipos[numerica ? "number" : "string"], todos.length - l.length, new Set(l).size, ...contas];
        }), r);
      }
      const g = achar(t, nome, linha), grupos = new Map();
      for (const l of t) grupos.set(l[g], [...(grupos.get(l[g]) ?? []), l]);
      const contas = t.colunas.flatMap((_, c) => (c !== g && t.some((l) => !vazio(l[c])) && t.every((l) => vazio(l[c]) || typeof l[c] === "number") ? [c] : []));
      return tabela([...grupos].sort((a, b) => vazio(a[0]) - vazio(b[0]) || ordem(a[0], b[0])).map(([valor, ls]) => [valor ?? "", ls.length, ...contas.map((c) => {
        const l = ls.map((x) => x[c]).filter((v) => !vazio(v));
        return l.length ? curto(media(l)) : "";
      })]), [t.colunas[g], frases.quantidade, ...contas.map((c) => frases.mediaDe(t.colunas[c]))]);
    },
    calcule: (conta, dados, nome, outro, linha) => {
      const qual = Object.keys(CONTAS).find((c) => CONTAS[c].some((n) => chave(n) === chave(conta))) ?? falhar("conta", linha, conta, Object.values(CONTAS).map((c) => c[{ pt: 0, en: 1, es: 2 }[idioma]] ?? c[0]).join(", "));
      const eTabela = Array.isArray(dados) && (dados.colunas || dados.some(Array.isArray));
      const t = eTabela ? conferir(dados, linha) : null;
      const pegar = (v) => { const c = achar(t, v, linha); return [t.map((l) => l[c]), t.colunas[c]]; };
      if (qual === "correlacao") {
        const [[a, na], [b, nb]] = t ? [pegar(nome), pegar(outro)] : [[lista(dados, linha), 1], [lista(nome, linha), 2]];
        if (a.length !== b.length) falhar("tamanhos", linha, a.length, b.length);
        const pares = a.map((v, i) => [v, b[i]]).filter((p) => !p.some(vazio));
        const r = correlacao(numeros(pares.map((p) => p[0]), na, linha, 2), numeros(pares.map((p) => p[1]), nb, linha, 2));
        return Number.isNaN(r) ? falhar("iguais", linha) : curto(r);
      }
      if (t && nome === undefined) falhar("qualColuna", linha, conta, t.colunas[0]);
      const [valores, titulo] = t ? pegar(nome) : [lista(dados, linha), conta];
      const cheios = valores.filter((v) => !vazio(v));
      if (qual === "quantidade") return cheios.length;
      if (qual === "comum") return cheios.length ? maisComum(cheios) : falhar("poucos", linha, 1);
      return curto(FAZER[qual](numeros(valores, titulo, linha, qual === "desvio" ? 2 : 1)));
    },
    compare: (a, b, valor, linha) => {
      let nomes = ["1", "2"], grupos = [a, b];
      if (valor !== undefined) {
        const t = conferir(a, linha), g = achar(t, b, linha), c = achar(t, valor, linha);
        nomes = [...new Set(t.map((l) => l[g]).filter((v) => !vazio(v)))];
        if (nomes.length !== 2) falhar("doisGrupos", linha, t.colunas[g], nomes.length);
        grupos = nomes.map((n) => t.filter((l) => l[g] === n).map((l) => l[c]));
      }
      const [x, y] = grupos.map((g, i) => numeros(lista(g, linha), nomes[i], linha, 2));
      const r = welch(x, y) ?? falhar("iguais", linha);
      const m = frases.comparacao;
      return tabela([[frases.mediaDe(nomes[0]), media(x)], [frases.mediaDe(nomes[1]), media(y)], [m[2], media(x) - media(y)], ["t", r.t], [m[3], r.graus], [m[4], r.p]].map(([n, v]) => [n, curto(v)]), m.slice(0, 2));
    },
    /** A tabela em texto, alinhada. Só as primeiras linhas. */
    desenhar: (dados, linha) => {
      const t = conferir(Array.isArray(dados) && dados.length && !dados.some(Array.isArray) ? dados.map((v) => [v]) : dados, linha);
      const LINHAS = 20, COLUNAS = 12, LARGURA = 28;
      const celula = (v) => { const x = Array.from(typeof v === "boolean" ? frases[v ? "sim" : "nao"] : String(v ?? "").replace(/\s+/g, " ")); return x.length > LARGURA ? `${x.slice(0, LARGURA - 1).join("")}…` : x.join(""); };
      const grade = [t.colunas, ...t.slice(0, LINHAS)].map((l) => l.slice(0, COLUNAS).map(celula));
      const largo = grade[0].map((_, c) => Math.max(...grade.map((l) => Array.from(l[c]).length)));
      const direita = grade[0].map((_, c) => t.every((l) => vazio(l[c]) || typeof l[c] === "number"));
      const por = (l) => l.map((x, c) => { const falta = " ".repeat(largo[c] - Array.from(x).length); return direita[c] ? falta + x : x + falta; }).join(" | ").trimEnd();
      return [por(grade[0]), largo.map((n) => "-".repeat(n)).join("-|-"), ...grade.slice(1).map(por), frases.mostrando(t.length, t.colunas.length, Math.min(t.length, LINHAS), Math.min(t.colunas.length, COLUNAS))].join("\n");
    },
  };
}
