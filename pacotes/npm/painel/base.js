// Peças usadas por todas as telas. Tudo que vem dos projetos entra como texto, nunca como HTML.
const CHAVE = document.querySelector('meta[name="ptg-chave"]').content;
export const $ = (id) => document.getElementById(id);

const montar = (e, props, filhos) => {
  for (const [k, v] of Object.entries(props)) {
    if (v === false || v === null || v === undefined) continue;
    if (k.startsWith("on")) e.addEventListener(k.slice(2), v);
    else if (k === "value") e.value = v;
    else e.setAttribute(k, v === true ? "" : v);
  }
  e.append(...filhos.flat(Infinity).filter((f) => f !== null && f !== undefined && f !== false));
  return e;
};
/** Cria um elemento: el("p", { class: "x" }, "texto", outro). */
export const el = (nome, props = {}, ...filhos) => {
  const e = document.createElement(nome);
  // O valor de um <select> só vale depois que as opções existem.
  const { value, ...resto } = props;
  montar(e, resto, filhos);
  if (value !== undefined && value !== null) e.value = value;
  return e;
};
export const svg = (nome, props = {}, ...filhos) => montar(document.createElementNS("http://www.w3.org/2000/svg", nome), props, filhos);

const DESENHOS = {
  inicio: "M4 13h6V4H4zM14 20h6v-9h-6zM4 20h6v-3H4zM14 7h6V4h-6z",
  projetos: "M3 6h6l2 2h10v11H3z",
  geral: "M4 19V9M10 19V5M16 19v-7M21 19H3",
  tabelas: "M4 5h16v14H4zM4 10h16M10 5v14",
  mapa: "M3 4h7v6H3zM14 14h7v6h-7zM10 7h5v7",
  sql: "M4 5h16v14H4zM7 9l3 3-3 3M12 15h5",
  copias: "M4 12a8 8 0 1 0 3-6.2M4 4v4h4M12 8v4l3 2",
  registros: "M8 6h12M8 12h12M8 18h12M4 6h.01M4 12h.01M4 18h.01",
  configuracoes: "M4 7h9M17 7h3M4 17h3M11 17h9M15 5v4M9 15v4",
  computador: "M3 5h18v11H3zM9 20h6M12 16v4",
  instalar: "M12 4v11M7 11l5 5 5-5M4 20h16",
  pasta: "M3 6h6l2 2h10v11H3zM12 11v5M9.5 13.5h5",
  docker: "M3 12h18c-1 5-5 7-9 7s-8-2-9-7zM6 9h3v3M10 9h3v3M10 5h3v4M14 9h3v3",
  conselhos: "M9 18h6M10 21h4M12 3a6 6 0 0 0-3.5 10.9c.6.5 1 1.3 1 2.1h5c0-.8.4-1.6 1-2.1A6 6 0 0 0 12 3z",
  codigo: "M8 7l-5 5 5 5M16 7l5 5-5 5M14 4l-4 16",
  funcoes: "M13 3L5 14h6l-1 7 8-11h-6z",
  agenda: "M4 6h16v14H4zM4 10h16M8 3v5M16 3v5",
  versoes: "M6 4v10M6 14a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5zM18 4a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5zM18 9c0 5-6 4-10 6",
  variaveis: "M15 3a6 6 0 0 0-5.7 7.9L3 17v4h4l1-3h3v-3l2.1-2.3A6 6 0 1 0 15 3zM16 8h.01",
  ia: "M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8zM19 16v5M16.5 18.5h5",
  dados: "M4 6c0-1.7 3.6-3 8-3s8 1.3 8 3-3.6 3-8 3-8-1.3-8-3zM4 6v12c0 1.7 3.6 3 8 3s8-1.3 8-3V6M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3",
  saude: "M3 12h4l2-6 4 12 2.5-6H21",
  site: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18",
  historico: "M5 4h14v16H5zM9 9h6M9 13h6M9 17h3",
  abrir: "M13 5h6v6M19 5l-8 8M17 14v5H5V7h5",
};
export const icone = (nome) => svg("svg", { viewBox: "0 0 24 24", class: "icone", "aria-hidden": "true" }, svg("path", { d: DESENHOS[nome] }));

export async function pedir(rota, corpo) {
  let r;
  try {
    r = await fetch(rota, { method: corpo ? "POST" : "GET", headers: { "x-ptg-chave": CHAVE }, body: corpo && JSON.stringify(corpo) });
  } catch {
    throw new Error("O painel foi fechado. Abra de novo com “Abrir painel” ou “ptg painel”.");
  }
  const resposta = await r.json();
  if (!r.ok) throw new Error(resposta.erro);
  return resposta;
}
/** Lê uma rota do projeto: ler(p, "banco", { tabela: "dados" }). */
export const ler = (p, rota, mais = {}) => pedir(`/api/${rota}?${new URLSearchParams({ projeto: p.pasta, ...mais })}`);

let apagar;
export function avisar(texto, erro = false) {
  clearTimeout(apagar);
  Object.assign($("aviso"), { textContent: texto, hidden: false, className: erro ? "aviso erro" : "aviso" });
  apagar = setTimeout(() => { $("aviso").hidden = true; }, erro ? 20_000 : 6000);
}

/** Faz uma ação do projeto e avisa. Devolve se deu certo. */
export async function executar(p, acao, corpo, certo) {
  try {
    await pedir("/api/acao", { projeto: p.pasta, acao, ...corpo });
    avisar(certo);
    return true;
  } catch (e) {
    avisar(e.message, true);
    return false;
  }
}

/** Janela com campos. `salvar` recebe os valores; se falhar, a mensagem aparece na própria janela. Se devolver `false`, ela continua aberta. */
export function janela(titulo, conteudo, texto, salvar, tipo = "principal") {
  const falha = el("p", { class: "falha", role: "alert", hidden: true });
  const sim = el("button", { class: `botao ${tipo}` }, texto);
  return new Promise((pronto) => {
    let certo = false;
    const caixa = el("dialog", { "aria-labelledby": "janela-titulo", onclose: () => { caixa.remove(); pronto(certo); } },
      el("form", { onsubmit: async (e) => {
        e.preventDefault();
        sim.disabled = true;
        try {
          falha.hidden = true;
          if ((await salvar(new FormData(e.target))) === false) return;
          certo = true;
          caixa.close();
        } catch (erro) {
          falha.textContent = erro.message;
          falha.hidden = false;
        } finally {
          sim.disabled = false;
        }
      } },
      el("h2", { id: "janela-titulo" }, titulo), conteudo, falha,
      el("div", { class: "acoes" }, el("button", { type: "button", class: "botao", autofocus: tipo === "perigo", onclick: () => caixa.close() }, "Voltar"), sim)));
    document.body.append(caixa);
    caixa.showModal();
  });
}
export const confirmar = (titulo, texto, sim, tipo = "perigo") => janela(titulo, el("p", {}, texto), sim, () => {}, tipo);

export const botao = (texto, onclick, tipo = "", disabled = false) => el("button", { type: "button", class: `botao ${tipo}`, onclick, disabled }, texto);
export const numero = (n) => n.toLocaleString("pt-BR");
export const plural = (n, um, muitos) => `${numero(n)} ${n === 1 ? um : muitos}`;
export const tamanho = (b) => {
  const n = b < 1024 ? 0 : Math.min(4, Math.floor(Math.log2(b) / 10));
  return `${(b / 1024 ** n).toLocaleString("pt-BR", { maximumFractionDigits: n ? 1 : 0 })} ${["B", "KB", "MB", "GB", "TB"][n]}`;
};
export const tempo = (s) => (s < 60 ? "menos de 1 min" : s < 3600 ? `${Math.floor(s / 60)} min` : `${Math.floor(s / 3600)} h ${Math.floor((s % 3600) / 60)} min`);
export const hora = (ms, segundos = true) => new Date(ms).toLocaleTimeString("pt-BR", segundos ? {} : { hour: "2-digit", minute: "2-digit" });

/** Guarda escolhas da pessoa neste navegador. */
export const lembrar = {
  ler(chave, padrao) { try { return JSON.parse(localStorage.getItem(`ptg-${chave}`)) ?? padrao; } catch { return padrao; } },
  guardar(chave, valor) { try { localStorage.setItem(`ptg-${chave}`, JSON.stringify(valor)); } catch { /* navegador sem espaço */ } },
};

/** Baixa uma tabela em CSV. Um ' antes de = + - @ impede o Excel de executar o texto. */
export function baixar(nome, linhas) {
  const celula = (v) => { const x = String(v ?? "").replace(/^(?=[=+\-@\t\r])/, "'"); return /[",;\n\r]/.test(x) ? `"${x.replaceAll('"', '""')}"` : x; };
  const url = URL.createObjectURL(new Blob(["\ufeff", linhas.map((l) => l.map(celula).join(",")).join("\r\n")], { type: "text/csv" }));
  el("a", { href: url, download: nome }).click();
  setTimeout(() => URL.revokeObjectURL(url), 10_000);
}

/** Bloco com título. */
export const bloco = (titulo, ...filhos) => el("section", { class: "bloco" }, titulo && el("h2", {}, titulo), filhos);
export const tabela = (cabecalhos, linhas) => el("div", { class: "tabela", tabindex: 0, role: "group", "aria-label": "Tabela" }, el("table", {},
  el("thead", {}, el("tr", {}, cabecalhos.map((c) => el("th", { scope: "col" }, c)))),
  el("tbody", {}, linhas.map((l) => el("tr", {}, l.map((c) => el("td", {}, c)))))));
