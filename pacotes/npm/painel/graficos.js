// Gráficos em SVG, sem biblioteca. Cada um recebe dados novos sem perder o ponto que a pessoa está lendo.
import { el, hora, numero, svg, tabela } from "./base.js";

const ALTURA = 170;
const MARGEM = { cima: 10, baixo: 24, esquerda: 40, direita: 12 };

/** Área comum: redesenha quando muda o tamanho e mostra o valor no mouse, no toque e nas setas do teclado. */
function area(nome, desenhar) {
  const dica = el("div", { class: "dica", hidden: true });
  const caixa = el("div", { class: "grafico" }, dica);
  let dados = null;
  let alvo = null;
  let pontos = [];
  let figura = null;

  const marcar = () => {
    const guia = figura?.querySelector(".guia");
    const p = alvo === null ? null : pontos[Math.max(0, Math.min(alvo, pontos.length - 1))];
    dica.hidden = !p;
    if (!guia) return;
    guia.replaceChildren(...(p ? [
      svg("line", { x1: p.x, x2: p.x, y1: MARGEM.cima, y2: ALTURA - MARGEM.baixo, class: "mira" }),
      ...(p.y === undefined ? [] : [svg("circle", { cx: p.x, cy: p.y, r: 5, class: "ponto" })]),
    ] : []));
    if (!p) return;
    dica.replaceChildren(...p.dica.map((t, i) => el(i ? "span" : "strong", {}, t)));
    dica.style.left = `${Math.max(0, Math.min(p.x - dica.offsetWidth / 2, caixa.clientWidth - dica.offsetWidth))}px`;
  };
  const pintar = () => {
    const largura = caixa.clientWidth;
    if (!dados || largura < 60) return;
    const r = desenhar(dados, largura);
    pontos = r.pontos;
    const nova = svg("svg", {
      viewBox: `0 0 ${largura} ${ALTURA}`, width: largura, height: ALTURA, role: "img", tabindex: 0, "aria-label": `${nome}. ${r.resumo}`,
      onpointermove: (e) => {
        if (!pontos.length) return;
        const x = e.clientX - nova.getBoundingClientRect().left;
        alvo = pontos.reduce((melhor, p, i) => (Math.abs(p.x - x) < Math.abs(pontos[melhor].x - x) ? i : melhor), 0);
        marcar();
      },
      onpointerleave: () => { alvo = null; marcar(); },
      onblur: () => { if (nova.isConnected) { alvo = null; marcar(); } },
      onkeydown: (e) => {
        const passo = { ArrowLeft: -1, ArrowRight: 1 }[e.key];
        if (!passo || !pontos.length) return;
        e.preventDefault();
        alvo = Math.max(0, Math.min(pontos.length - 1, (alvo ?? (passo > 0 ? -1 : pontos.length)) + passo));
        marcar();
      },
    }, r.partes, svg("g", { class: "guia" }));
    const comFoco = document.activeElement === figura;
    if (figura) figura.replaceWith(nova); else caixa.append(nova);
    figura = nova;
    if (comFoco) figura.focus({ preventScroll: true });
    marcar();
  };
  new ResizeObserver(pintar).observe(caixa);
  return { caixa, mostrar(novos) { dados = novos; pintar(); } };
}

const linhasDeFundo = (valores, y, largura, texto) => valores.map((v) => [
  svg("line", { x1: MARGEM.esquerda, x2: largura - MARGEM.direita, y1: y(v), y2: y(v), class: v === 0 ? "eixo" : "grade" }),
  svg("text", { x: MARGEM.esquerda - 8, y: y(v) + 4, "text-anchor": "end" }, texto(v)),
]);

/** Linha de porcentagem nos últimos 10 minutos. `pontos`: [{ quando, valor }]. */
export function linha(nome) {
  const JANELA = 10 * 60_000;
  return area(nome, (pontos, largura) => {
    const agora = pontos.at(-1)?.quando ?? Date.now();
    const x = (q) => MARGEM.esquerda + (1 - (agora - q) / JANELA) * (largura - MARGEM.esquerda - MARGEM.direita);
    const y = (v) => MARGEM.cima + (1 - v / 100) * (ALTURA - MARGEM.cima - MARGEM.baixo);
    const usados = pontos.filter((p) => agora - p.quando <= JANELA).map((p) => ({ x: x(p.quando), y: y(p.valor), dica: [`${p.valor}%`, hora(p.quando)] }));
    const caminho = usados.map((p, i) => `${i ? "L" : "M"}${p.x.toFixed(1)} ${p.y.toFixed(1)}`).join("");
    const fim = usados.at(-1);
    return {
      pontos: usados,
      resumo: `Agora: ${pontos.at(-1)?.valor ?? 0}%.`,
      partes: [
        linhasDeFundo([0, 50, 100], y, largura, (v) => `${v}%`),
        [["start", agora - JANELA, "há 10 min"], ["middle", agora - JANELA / 2, "há 5 min"], ["end", agora, "agora"]]
          .map(([ancora, q, t]) => svg("text", { x: x(q), y: ALTURA - 6, "text-anchor": ancora }, t)),
        fim && svg("path", { d: `${caminho}L${fim.x} ${y(0)}L${usados[0].x} ${y(0)}Z`, class: "fundo-1" }),
        fim && svg("path", { d: caminho, class: "linha-1" }),
        fim && svg("circle", { cx: fim.x, cy: fim.y, r: 4, class: "ponto" }),
      ],
    };
  });
}

/** Coluna com o topo arredondado e a base reta. */
const coluna = (x, y, largura, altura, classe, redonda) => {
  const r = redonda ? Math.min(4, largura / 2, altura) : 0;
  return svg("path", { class: classe, d: `M${x} ${y + altura}V${y + r}Q${x} ${y} ${x + r} ${y}H${x + largura - r}Q${x + largura} ${y} ${x + largura} ${y + r}V${y + altura}Z` });
};

/** Pedidos por minuto na última hora. `minutos`: [{ minuto, certos, erros }]. */
export function pedidosPorMinuto(nome) {
  const g = area(nome, (minutos, largura) => {
    const agora = Math.floor(Date.now() / 60_000);
    const por = new Map(minutos.map((m) => [m.minuto, m]));
    const itens = Array.from({ length: 60 }, (_, i) => por.get(agora - 59 + i) ?? { minuto: agora - 59 + i, certos: 0, erros: 0 });
    const maior = Math.max(...itens.map((m) => m.certos + m.erros));
    const passo = [1, 2, 5].flatMap((n) => [n, n * 10, n * 100, n * 1000, n * 10000]).sort((a, b) => a - b).find((n) => n * 2 >= maior) ?? Math.ceil(maior / 2);
    const util = largura - MARGEM.esquerda - MARGEM.direita;
    const vaga = util / 60;
    const larg = Math.min(24, Math.max(2, vaga - 2));
    const y = (v) => MARGEM.cima + (1 - v / (passo * 2)) * (ALTURA - MARGEM.cima - MARGEM.baixo);
    return {
      resumo: `${numero(itens.reduce((s, m) => s + m.certos + m.erros, 0))} na última hora.`,
      pontos: itens.map((m, i) => ({
        x: MARGEM.esquerda + vaga * (i + 0.5),
        dica: [`${numero(m.certos + m.erros)} ${m.certos + m.erros === 1 ? "pedido" : "pedidos"}`, hora(m.minuto * 60_000, false), m.erros ? `${numero(m.erros)} com erro` : "nenhum erro"],
      })),
      partes: [
        linhasDeFundo([0, passo, passo * 2], y, largura, numero),
        [["start", 0, "há 1 hora"], ["middle", 0.5, "há 30 min"], ["end", 1, "agora"]]
          .map(([ancora, f, t]) => svg("text", { x: MARGEM.esquerda + util * f, y: ALTURA - 6, "text-anchor": ancora }, t)),
        itens.map((m, i) => {
          const x = MARGEM.esquerda + vaga * i + (vaga - larg) / 2;
          const base = y(0);
          const certos = base - y(m.certos);
          const erros = base - y(m.erros);
          const folga = m.certos && m.erros ? 2 : 0;
          return [
            m.certos > 0 && coluna(x, base - certos, larg, certos, "serie-1", !m.erros),
            m.erros > 0 && coluna(x, base - certos - erros, larg, Math.max(1, erros - folga), "serie-erro", true),
          ];
        }),
      ],
    };
  });
  g.caixa.append(el("p", { class: "legenda" }, el("span", { class: "chave-1" }, "Certos"), el("span", { class: "chave-erro" }, "Com erro (código 400 ou mais)")));
  return g;
}

/** Barras deitadas, da maior para a menor. Com `false`, na ordem recebida. `itens`: [{ nome, valor, texto }]. */
export function barras(ordenar = true) {
  const caixa = el("ul", { class: "barras" });
  return {
    caixa,
    mostrar(itens) {
      const maior = Math.max(1, ...itens.map((i) => i.valor));
      const ordem = ordenar ? [...itens].sort((a, b) => b.valor - a.valor) : itens;
      const nova = JSON.stringify(ordem);
      if (caixa.dataset.itens === nova) return;
      caixa.dataset.itens = nova;
      caixa.replaceChildren(...ordem.map((i) => {
        const barra = el("span", { class: "barra" });
        barra.style.width = `${(i.valor / maior) * 100}%`;
        return el("li", { title: `${i.nome}: ${i.texto}` }, el("span", { class: "nome" }, i.nome), el("span", { class: "trilho" }, barra), el("span", { class: "valor" }, i.texto));
      }));
    },
  };
}

/** Meio círculo que mostra quanto já foi usado. */
export function medidor(nome) {
  const arco = "M12 60A48 48 0 0 1 108 60";
  const cheio = svg("path", { d: arco, pathLength: 100, class: "medida" });
  const valor = el("strong", {});
  const detalhe = el("span", { class: "suave" });
  const figura = svg("svg", { viewBox: "0 0 120 68", role: "img" }, svg("path", { d: arco, class: "trilha" }), cheio);
  return {
    caixa: el("div", { class: "medidor" }, el("h3", {}, nome), figura, valor, detalhe),
    mostrar({ parte, texto }) {
      const n = Math.round(parte * 100);
      const alto = n >= 90;
      cheio.setAttribute("stroke-dasharray", `${n} 200`);
      cheio.setAttribute("class", n === 0 ? "medida vazia" : alto ? "medida alta" : "medida");
      figura.setAttribute("aria-label", `${nome}: ${n}% em uso`);
      valor.textContent = `${n}%${alto ? " · quase cheio" : ""}`;
      detalhe.textContent = texto;
    },
  };
}

/** Bloco com título, gráfico e a mesma informação em números. */
export function quadro(titulo, legenda, grafico, numeros) {
  const lugar = el("div");
  let ultimos = null;
  const encher = () => { if (detalhes?.open && ultimos) lugar.replaceChildren(tabela(...numeros(ultimos))); };
  const detalhes = numeros && el("details", { ontoggle: encher }, el("summary", {}, "Ver números"), lugar);
  return {
    caixa: el("section", { class: "bloco" }, el("div", {}, el("h2", {}, titulo), legenda && el("p", { class: "suave" }, legenda)), grafico.caixa, detalhes),
    mostrar(dados) { ultimos = dados; grafico.mostrar(dados); encher(); },
  };
}
export const numerosDosMinutos = (minutos) => [["Minuto", "Certos", "Com erro"], [...minutos].reverse().map((m) => [hora(m.minuto * 60_000, false), numero(m.certos), numero(m.erros)])];
/** Uma leitura a cada 30 segundos basta para a tabela. */
export const numerosDaLinha = (pontos) => [["Hora", "Em uso"], pontos.filter((_, i) => (pontos.length - 1 - i) % 15 === 0).reverse().map((p) => [hora(p.quando), `${p.valor}%`])];
