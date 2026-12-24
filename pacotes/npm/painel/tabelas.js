// Telas do banco de dados: tabelas, mapa, SQL e cópias.
import { avisar, botao, confirmar, el, executar, icone, janela, lembrar, ler, numero, pedir, plural, svg, tabela, tamanho } from "./base.js";
import { barras } from "./graficos.js";

const TIPOS = { texto: "Texto", inteiro: "Número inteiro", decimal: "Número com vírgula", simnao: "Sim ou não", data: "Data" };
const NOMES = { TEXT: "texto", INTEGER: "número inteiro", REAL: "número com vírgula", BOOLEAN: "sim ou não", DATE: "data" };
const nomeDoTipo = (c) => NOMES[c.tipo] ?? (c.tipo.toLowerCase() || "qualquer");
const DA_LINGUAGEM = "dados";

const enviar = (p, corpo) => pedir("/api/acao", { projeto: p.pasta, acao: "banco", ...corpo });
const mudar = (p, corpo, certo) => executar(p, "banco", corpo, certo);
const vazio = (texto, ...mais) => el("section", { class: "bloco" }, el("p", {}, texto), mais);
const rotulo = (texto, campo) => el("label", {}, texto, campo);

// ---- Janelas

const opcoesDeTipo = (tabelas) => [
  ...Object.entries(TIPOS).map(([v, t]) => el("option", { value: v }, t)),
  ...(tabelas.length ? [el("optgroup", { label: "Ligar com outra tabela" }, tabelas.map((t) => el("option", { value: `liga:${t.nome}` }, `Linha de ${t.nome}`)))] : []),
];
const lerColuna = (nome, tipo) => (tipo.startsWith("liga:") ? { nome, liga: tipo.slice(5) } : { nome, tipo });
const linhaDeColuna = (tabelas) => {
  const linha = el("div", { class: "campos nova-coluna" },
    rotulo("Nome da coluna", el("input", { name: "coluna", required: true, maxlength: 60 })),
    rotulo("O que ela guarda", el("select", { name: "tipo" }, opcoesDeTipo(tabelas))),
    botao("Tirar", () => linha.remove()));
  return linha;
};

function novaTabela(p, tabelas, depois) {
  const colunas = el("div", { class: "pilha" }, linhaDeColuna(tabelas));
  let nome;
  return janela("Nova tabela", [
    rotulo("Nome da tabela", el("input", { name: "nome", required: true, maxlength: 60, placeholder: "clientes" })),
    el("p", { class: "suave" }, "A coluna id é criada sozinha. Ela dá um número para cada linha. O código .ptg ainda não lê tabelas novas, só a tabela dados."),
    colunas,
    el("div", {}, botao("Mais uma coluna", () => { const l = linhaDeColuna(tabelas); colunas.append(l); l.querySelector("input").focus(); })),
  ], "Criar tabela", async (f) => {
    nome = f.get("nome").trim();
    const tipos = f.getAll("tipo");
    await enviar(p, { operacao: "criar-tabela", nome, colunas: f.getAll("coluna").map((c, i) => lerColuna(c, tipos[i])) });
  }).then((certo) => { if (certo) { avisar(`Tabela ${nome} criada.`); depois(nome); } });
}

/** Campo certo para o tipo da coluna. Se o valor não combina com o tipo, vira texto. */
function campo(coluna, valor, props) {
  const v = valor ?? "";
  if (coluna.tipo === "BOOLEAN" && ["", 0, 1].includes(v)) {
    return el("select", { ...props, value: String(v) }, el("option", { value: "" }, "—"), el("option", { value: "1" }, "Sim"), el("option", { value: "0" }, "Não"));
  }
  if (coluna.tipo === "DATE" && (v === "" || /^\d{4}-\d{2}-\d{2}$/.test(v))) return el("input", { ...props, type: "date", value: v });
  if (["INTEGER", "REAL"].includes(coluna.tipo) && (v === "" || typeof v === "number")) return el("input", { ...props, type: "number", step: coluna.tipo === "REAL" ? "any" : 1, value: v });
  // Um campo comum apagaria as quebras de linha do texto.
  if (/\n/.test(v)) return el("textarea", { ...props, rows: 2, value: v });
  return el("input", { ...props, value: v });
}
const automatica = (c) => c.chave && c.tipo === "INTEGER";

function novaLinha(p, nome, colunas, depois) {
  return janela(`Nova linha em ${nome}`, el("div", { class: "campos" }, colunas.filter((c) => !automatica(c)).map((c) =>
    rotulo(c.liga ? `${c.nome} (número da linha de ${c.liga})` : c.nome, campo(c, null, { name: c.nome, required: c.obrigatoria || (nome === DA_LINGUAGEM) })))),
  "Criar linha", (f) => enviar(p, { operacao: "criar", tabela: nome, valores: Object.fromEntries(f) }))
    .then((certo) => { if (certo) { avisar("Linha criada."); depois(); } });
}

/** Lê um CSV com vírgula ou ponto e vírgula, com aspas ou sem. */
function lerCsv(texto) {
  const t = texto.replace(/^\ufeff/, "");
  const primeira = t.split("\n", 1)[0];
  const separador = primeira.split(";").length > primeira.split(",").length ? ";" : ",";
  const linhas = [[""]];
  let aspas = false;
  for (let i = 0; i < t.length; i++) {
    const c = t[i];
    const linha = linhas.at(-1);
    if (aspas) {
      if (c === '"' && t[i + 1] === '"') { linha[linha.length - 1] += '"'; i++; }
      else if (c === '"') aspas = false;
      else linha[linha.length - 1] += c;
    } else if (c === '"') aspas = true;
    else if (c === separador) linha.push("");
    else if (c === "\n") linhas.push([""]);
    else if (c !== "\r") linha[linha.length - 1] += c;
  }
  // “Baixar CSV” põe ' antes de = + - @ para o Excel não executar: aqui ele sai.
  return linhas.filter((l) => l.some((v) => v !== "")).map((l) => l.map((v) => v.replace(/^'(?=[=+\-@])/, "")));
}
function importarCsv(p, nome, depois) {
  return janela(`Importar para ${nome}`, [
    rotulo("Arquivo CSV", el("input", { type: "file", name: "arquivo", accept: ".csv,text/csv", required: true })),
    el("p", { class: "suave" }, "A primeira linha precisa ter os nomes das colunas. Entram todas as linhas ou nenhuma."),
  ], "Importar", async (f) => {
    const arquivo = f.get("arquivo");
    if (arquivo.size > 800_000) throw new Error("O arquivo passa de 800 KB. Divida em partes menores.");
    const [colunas, ...linhas] = lerCsv(await arquivo.text());
    await enviar(p, { operacao: "importar", tabela: nome, colunas: colunas?.map((c) => c.trim()), linhas });
  }).then((certo) => { if (certo) { avisar("Linhas importadas."); depois(); } });
}

// ---- Tabelas

let vista = {};
const inicio = (nome) => ({ tabela: nome, pagina: 0, busca: "", coluna: "", ordem: "", desc: "", parte: "linhas" });

export async function telaTabelas(alvo, p, pedida) {
  const { tabelas } = await ler(p, "esquema");
  if (!alvo.isConnected) return;
  const abrir = (nome) => { vista = inicio(nome); telaTabelas(alvo, p); };
  if (!tabelas.length) {
    return alvo.replaceChildren(vazio("Este projeto ainda não tem tabelas.",
      el("p", { class: "suave" }, "Uma tabela nasce quando o programa usa guarde, ou quando você cria uma aqui."),
      el("div", { class: "acoes" }, botao("Nova tabela", () => novaTabela(p, tabelas, abrir), "principal", !p.gerado)),
      !p.gerado && el("p", { class: "suave" }, "Compile o projeto uma vez para criar tabelas.")));
  }
  if (pedida && pedida !== vista.tabela) vista = inicio(pedida);
  const atual = tabelas.find((t) => t.nome === vista.tabela) ?? tabelas[0];
  if (atual.nome !== vista.tabela) vista = inicio(atual.nome);
  const conteudo = el("section", { class: "bloco" });
  alvo.replaceChildren(el("div", { class: "duas" },
    el("section", { class: "bloco lista" }, el("h2", {}, "Tabelas"),
      el("ul", {}, tabelas.map((t) => el("li", {}, el("button", { type: "button", "aria-current": t === atual && "true", onclick: () => abrir(t.nome) },
        el("span", {}, t.nome), el("span", { class: "suave" }, numero(t.linhas)))))),
      botao("Nova tabela", () => novaTabela(p, tabelas, abrir))),
    conteudo));
  await mostrarTabela(conteudo, p, atual, tabelas, () => telaTabelas(alvo, p));
}

async function mostrarTabela(lugar, p, atual, tabelas, recarregar) {
  const nome = atual.nome;
  const fixa = nome === DA_LINGUAGEM;
  const ir = (mais) => { Object.assign(vista, mais); recarregar(); };
  const linhas = el("div", { class: "pilha" });
  const parte = (id, texto) => el("button", { type: "button", "aria-pressed": String(vista.parte === id), onclick: () => ir({ parte: id }) }, texto);
  lugar.replaceChildren(
    el("div", { class: "cabeca" }, el("h2", {}, nome), el("div", { class: "partes", role: "group", "aria-label": "O que mostrar" }, parte("linhas", "Linhas"), parte("colunas", "Colunas"))),
    ...(fixa ? [el("p", { class: "suave" }, "Aqui ficam os valores que o programa guarda com guarde. Só as linhas podem mudar.")] : []),
    linhas);
  if (vista.parte === "colunas") return mostrarColunas(linhas, p, atual, tabelas, fixa, recarregar);

  const desenhar = async () => {
    const b = await ler(p, "banco", vista);
    if (!linhas.isConnected) return;
    const paginas = Math.max(1, Math.ceil(b.total / b.porPagina));
    if (vista.pagina >= paginas) { vista.pagina = paginas - 1; return desenhar(); }
    const pagina = (n) => { vista.pagina = n; desenhar().catch((e) => avisar(e.message, true)); };
    const ordenar = (c) => el("button", { type: "button", class: "ordem", title: `Ordenar por ${c.nome}`, onclick: () => { vista.desc = vista.ordem === c.nome && !vista.desc ? "1" : ""; vista.ordem = c.nome; pagina(0); } },
      el("span", {}, `${c.nome}${vista.ordem === c.nome ? (vista.desc ? " ↓" : " ↑") : ""}`), el("small", {}, c.chave ? "chave" : c.liga ? `liga com ${c.liga}` : nomeDoTipo(c)));
    grade.replaceChildren(
      b.linhas.length ? tabela([...b.colunas.map(ordenar), "Ação"], b.linhas.map((l) => [
        ...l.valores.map((v, i) => {
          const c = b.colunas[i];
          if (l.id === null || automatica(c) || v === "(arquivo)") return String(v ?? "");
          const antes = v ?? "";
          return campo(c, v, {
            "aria-label": `${c.nome} da linha ${l.id}`,
            onchange: async (e) => {
              if (!(await mudar(p, { operacao: "mudar", tabela: nome, id: l.id, coluna: c.nome, valor: e.target.value }, "Valor salvo."))) e.target.value = antes;
            },
          });
        }),
        l.id !== null && botao("Apagar", async () => {
          if (await confirmar("Apagar esta linha?", "Não dá para desfazer.", "Apagar") && await mudar(p, { operacao: "apagar", tabela: nome, id: l.id }, "Linha apagada.")) recarregar();
        }, "perigo pequeno"),
      ])) : el("p", {}, vista.busca ? "Nada encontrado." : "Esta tabela está vazia."),
      el("div", { class: "cabeca" }, el("p", { class: "suave" }, `${plural(b.total, "linha", "linhas")}. Mude um valor e aperte Enter para salvar.`),
        paginas > 1 && el("div", { class: "acoes" }, botao("Anterior", () => pagina(vista.pagina - 1), "pequeno", vista.pagina === 0), el("span", {}, `Página ${vista.pagina + 1} de ${paginas}`), botao("Próxima", () => pagina(vista.pagina + 1), "pequeno", vista.pagina + 1 >= paginas))));
  };
  const grade = el("div", { class: "pilha" }, "Lendo…");
  let espera;
  const procurar = (mais) => { Object.assign(vista, mais, { pagina: 0 }); clearTimeout(espera); espera = setTimeout(() => desenhar().catch((e) => avisar(e.message, true)), 250); };
  linhas.append(el("div", { class: "barra-de-uso" },
    el("input", { type: "search", placeholder: "Procurar nas linhas", "aria-label": "Procurar nas linhas", value: vista.busca, oninput: (e) => procurar({ busca: e.target.value }) }),
    el("select", { "aria-label": "Onde procurar", value: vista.coluna, onchange: (e) => procurar({ coluna: e.target.value }) },
      el("option", { value: "" }, "Em todas as colunas"), atual.colunas.map((c) => el("option", { value: c.nome }, `Só em ${c.nome}`))),
    botao("Nova linha", () => novaLinha(p, nome, atual.colunas, recarregar), "principal"),
    botao("Importar CSV", () => importarCsv(p, nome, recarregar)),
    botao("Baixar CSV", async () => {
      try {
        const { texto } = await ler(p, "csv", { tabela: nome });
        const url = URL.createObjectURL(new Blob([texto], { type: "text/csv" }));
        el("a", { href: url, download: `${nome}.csv` }).click();
        setTimeout(() => URL.revokeObjectURL(url), 10_000);
      } catch (e) { avisar(e.message, true); }
    })), grade);
  await desenhar();
}

function mostrarColunas(lugar, p, atual, tabelas, fixa, recarregar) {
  const nome = atual.nome;
  const trocarNome = (titulo, antigo, corpo, depois) => janela(titulo, rotulo("Novo nome", el("input", { name: "nome", required: true, maxlength: 60, value: antigo })), "Salvar nome",
    async (f) => { await enviar(p, { ...corpo, nome: f.get("nome") }); depois?.(f.get("nome").trim()); })
    .then((certo) => { if (certo) { avisar("Nome trocado."); recarregar(); } });
  lugar.replaceChildren(
    tabela(["Coluna", "O que guarda", "Ligação", "Ações"], atual.colunas.map((c) => [
      c.nome, c.chave ? `${nomeDoTipo(c)}, chave` : nomeDoTipo(c), c.liga ? `linha de ${c.liga}` : "—",
      !fixa && !c.chave ? el("div", { class: "acoes" },
        botao("Renomear", () => trocarNome(`Renomear ${c.nome}`, c.nome, { operacao: "renomear-coluna", tabela: nome, coluna: c.nome }), "pequeno"),
        botao("Apagar", async () => {
          if (await confirmar(`Apagar a coluna ${c.nome}?`, "Os valores dela somem de todas as linhas. O painel guarda uma cópia do banco antes.", "Apagar coluna")
            && await mudar(p, { operacao: "apagar-coluna", tabela: nome, coluna: c.nome }, "Coluna apagada. A cópia está em Cópias.")) recarregar();
        }, "perigo pequeno")) : "—",
    ])),
    ...(fixa ? [] : [el("div", { class: "acoes" },
      botao("Nova coluna", () => janela(`Nova coluna em ${nome}`, el("div", { class: "campos" },
        rotulo("Nome da coluna", el("input", { name: "coluna", required: true, maxlength: 60 })),
        rotulo("O que ela guarda", el("select", { name: "tipo" }, opcoesDeTipo(tabelas)))), "Criar coluna",
      (f) => enviar(p, { operacao: "criar-coluna", tabela: nome, coluna: lerColuna(f.get("coluna"), f.get("tipo")) }))
        .then((certo) => { if (certo) { avisar("Coluna criada."); recarregar(); } }), "principal"),
      botao("Renomear tabela", () => trocarNome(`Renomear a tabela ${nome}`, nome, { operacao: "renomear-tabela", tabela: nome }, (novo) => { vista.tabela = novo; })),
      botao("Apagar tabela", async () => {
        if (await confirmar(`Apagar a tabela ${nome}?`, `Ela tem ${plural(atual.linhas, "linha", "linhas")}. O painel guarda uma cópia do banco antes.`, "Apagar tabela")
          && await mudar(p, { operacao: "apagar-tabela", tabela: nome }, "Tabela apagada. A cópia está em Cópias.")) recarregar();
      }, "perigo"))]));
}

// ---- Mapa: cada tabela é um cartão que dá para arrastar.

const CARTAO = 240;
export async function telaMapa(alvo, p, rotaDaTabela) {
  const { tabelas } = await ler(p, "esquema");
  if (!alvo.isConnected) return;
  if (!tabelas.length) return alvo.replaceChildren(vazio("Este projeto ainda não tem tabelas para mostrar."));
  const chave = `mapa-${p.pasta}`;
  let lugares = lembrar.ler(chave, {});
  const quadro = el("div", { class: "mapa", role: "group", "aria-label": "Mapa das tabelas" });
  const linhas = svg("svg", { "aria-hidden": "true" });
  quadro.append(linhas);
  alvo.replaceChildren(el("section", { class: "bloco" },
    el("div", { class: "cabeca" }, el("p", { class: "suave" }, "Arraste pelo título para mudar de lugar, ou use as setas do teclado. As linhas mostram as tabelas ligadas."),
      botao("Arrumar", () => { lembrar.guardar(chave, {}); telaMapa(alvo, p, rotaDaTabela); })), quadro));

  // Quem é ligado fica à esquerda de quem liga, para as linhas não passarem atrás dos cartões.
  const ligadas = new Map(tabelas.map((t) => [t.nome, [...new Set(t.colunas.map((c) => c.liga).filter((l) => l && l !== t.nome))]]));
  const nivel = (nome, vistas = []) => (vistas.includes(nome) ? 0 : Math.max(0, ...(ligadas.get(nome) ?? []).map((l) => 1 + nivel(l, [...vistas, nome]))));
  const temLigacao = (nome) => ligadas.get(nome).length > 0 || [...ligadas.values()].some((l) => l.includes(nome));
  const porLinha = Math.max(1, Math.floor((quadro.clientWidth - 24) / (CARTAO + 72)), ...tabelas.map((t) => nivel(t.nome) + 1));
  const cartoes = new Map();
  const alturas = Array(porLinha).fill(24);
  const colocar = (c, x, y) => {
    c.x = Math.max(8, x); c.y = Math.max(8, y);
    c.caixa.style.left = `${c.x}px`; c.caixa.style.top = `${c.y}px`;
  };
  const ligar = () => {
    let largura = quadro.clientWidth, altura = 320;
    for (const c of cartoes.values()) { largura = Math.max(largura, c.x + CARTAO + 24); altura = Math.max(altura, c.y + c.caixa.offsetHeight + 24); }
    linhas.setAttribute("width", largura); linhas.setAttribute("height", altura);
    let ordem = 0;
    linhas.replaceChildren(...tabelas.flatMap((t) => t.colunas.filter((c) => c.liga && cartoes.has(c.liga)).map((c) => {
      const de = cartoes.get(t.nome), para = cartoes.get(c.liga);
      const y1 = de.y + de.linhas.get(c.nome).offsetTop + 16;
      const y2 = para.y + 20;
      const direita = para.x >= de.x + CARTAO;
      const mesmoLado = !direita && para.x + CARTAO > de.x;
      // Cada ligação dobra em um lugar um pouco diferente, para não ficarem uma em cima da outra.
      const desvio = (ordem++ % 5) * 10 - 20;
      const x1 = direita || mesmoLado ? de.x + CARTAO : de.x;
      const x2 = direita ? para.x : para.x + CARTAO;
      const meio = mesmoLado ? Math.max(x1, x2) + 30 + desvio : (x1 + x2) / 2 + desvio;
      return [svg("path", { d: `M${x1} ${y1}H${meio}V${y2}H${x2}` }), svg("circle", { cx: x2, cy: y2, r: 4 })];
    })).flat());
  };
  for (const t of [...tabelas].sort((a, b) => temLigacao(b.nome) - temLigacao(a.nome))) {
    const c = { linhas: new Map() };
    const titulo = el("button", { type: "button", class: "mapa-titulo", "aria-label": `Tabela ${t.nome}. Use as setas para mover.` }, t.nome);
    c.caixa = el("article", { class: "mapa-cartao" }, titulo, el("ul", {}, t.colunas.map((col) => {
      const li = el("li", {}, el("span", {}, `${col.nome}${col.chave ? " · chave" : ""}`), el("span", { class: "suave" }, col.liga ? `→ ${col.liga}` : nomeDoTipo(col)));
      c.linhas.set(col.nome, li);
      return li;
    })), el("a", { href: rotaDaTabela(t.nome) }, plural(t.linhas, "linha", "linhas")));
    cartoes.set(t.nome, c);
    quadro.append(c.caixa);
    const coluna = temLigacao(t.nome) ? nivel(t.nome) : alturas.indexOf(Math.min(...alturas));
    const salvo = lugares[t.nome];
    colocar(c, salvo?.[0] ?? 24 + coluna * (CARTAO + 72), salvo?.[1] ?? alturas[coluna]);
    alturas[coluna] += c.caixa.offsetHeight + 32;
    const guardar = () => { lugares = { ...lugares, [t.nome]: [c.x, c.y] }; lembrar.guardar(chave, lugares); };
    titulo.addEventListener("pointerdown", (e) => {
      if (e.button) return;
      titulo.setPointerCapture(e.pointerId);
      const [dx, dy] = [e.clientX - c.x, e.clientY - c.y];
      const mover = (m) => { colocar(c, m.clientX - dx, m.clientY - dy); ligar(); };
      titulo.addEventListener("pointermove", mover);
      titulo.addEventListener("lostpointercapture", () => { titulo.removeEventListener("pointermove", mover); guardar(); }, { once: true });
    });
    titulo.addEventListener("keydown", (e) => {
      const passo = { ArrowLeft: [-16, 0], ArrowRight: [16, 0], ArrowUp: [0, -16], ArrowDown: [0, 16] }[e.key];
      if (!passo) return;
      e.preventDefault();
      colocar(c, c.x + passo[0], c.y + passo[1]);
      ligar(); guardar();
    });
  }
  ligar();
}

// ---- SQL

export async function telaSql(alvo, p) {
  const { tabelas } = await ler(p, "esquema");
  if (!alvo.isConnected) return;
  if (!tabelas.length) return alvo.replaceChildren(vazio("Crie uma tabela antes de usar o SQL."));
  const chave = `sql-${p.pasta}`;
  const primeira = `"${tabelas[0].nome.replaceAll('"', '""')}"`;
  const texto = el("textarea", { id: "sql", rows: 7, spellcheck: "false", "aria-label": "Comando SQL", value: lembrar.ler(chave, `SELECT * FROM ${primeira} LIMIT 50`) });
  const saida = el("div", { class: "pilha", "aria-live": "polite" });
  const guardadas = el("div", { class: "acoes" });
  const chaveDas = `consultas-${p.pasta}`;
  const mostrarGuardadas = () => {
    const lista = lembrar.ler(chaveDas, []);
    guardadas.replaceChildren(...(lista.length ? [el("span", { class: "suave" }, "Suas consultas:"), ...lista.map((c) => el("span", { class: "acoes" }, exemplo(c.nome, c.sql),
      el("button", { type: "button", class: "botao pequeno", "aria-label": `Tirar ${c.nome}`, onclick: () => { lembrar.guardar(chaveDas, lembrar.ler(chaveDas, []).filter((x) => x.nome !== c.nome)); mostrarGuardadas(); } }, "×")))] : []));
  };
  const guardarConsulta = () => janela("Guardar consulta", rotulo("Nome", el("input", { name: "nome", required: true, maxlength: 40 })), "Guardar", (f) => {
    const nome = f.get("nome").trim();
    lembrar.guardar(chaveDas, [...lembrar.ler(chaveDas, []).filter((x) => x.nome !== nome), { nome, sql: texto.value }]);
    mostrarGuardadas();
  });
  const botaoRodar = botao("Executar", () => rodar(), "principal");
  const rodar = async (escrever = false) => {
    if (botaoRodar.disabled) return;
    botaoRodar.disabled = true;
    lembrar.guardar(chave, texto.value);
    let perguntar = false;
    try {
      const r = await enviar(p, { operacao: "sql", sql: texto.value, escrever });
      if (r.confirmar) perguntar = true;
      else mostrarResposta(saida, r);
    } catch (e) {
      saida.replaceChildren(el("p", { class: "falha" }, e.message));
    } finally {
      botaoRodar.disabled = false;
    }
    if (perguntar && await confirmar("Este comando muda o banco", "O painel guarda uma cópia do banco antes de executar.", "Executar mesmo assim")) rodar(true);
  };
  texto.addEventListener("keydown", (e) => { if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) { e.preventDefault(); rodar(); } });
  const exemplo = (nome, sql) => botao(nome, () => { texto.value = sql; texto.focus(); }, "pequeno");
  alvo.replaceChildren(
    el("section", { class: "bloco" },
      el("div", { class: "acoes" }, el("span", { class: "suave" }, "Exemplos:"),
        exemplo("Ver linhas", `SELECT * FROM ${primeira} LIMIT 50`),
        exemplo("Contar linhas", `SELECT count(*) AS total FROM ${primeira}`),
        exemplo("Ver tabelas", "SELECT name, sql FROM sqlite_schema WHERE type = 'table'")),
      guardadas, texto,
      el("div", { class: "acoes" }, botaoRodar, botao("Guardar consulta", guardarConsulta), el("span", { class: "suave" }, "ou aperte Ctrl + Enter"))),
    el("section", { class: "bloco" }, el("h2", {}, "Resultado"), saida));
  mostrarGuardadas();
  saida.append(el("p", { class: "suave" }, "O resultado aparece aqui."));
}

function mostrarResposta(saida, r) {
  if (!r.colunas.length) {
    return saida.replaceChildren(el("p", {}, r.mudou === null ? "Nenhuma linha encontrada." : `Pronto. ${plural(r.mudou, "linha mudou", "linhas mudaram")}.`));
  }
  const partes = [el("p", { class: "suave" }, `${plural(r.linhas.length, "linha", "linhas")} em ${r.ms} ms${r.mais ? ". Só as primeiras 500 aparecem" : ""}.`),
    tabela(r.colunas, r.linhas.map((l) => l.map((v) => (v === null ? el("span", { class: "suave" }, "vazio") : String(v)))))];
  // Um nome e um número por linha: dá para mostrar em barras.
  if (r.colunas.length === 2 && r.linhas.length > 1 && r.linhas.length <= 20 && r.linhas.every((l) => typeof l[1] === "number" && l[1] >= 0)) {
    const g = barras();
    g.mostrar(r.linhas.map((l) => ({ nome: String(l[0] ?? "vazio"), valor: l[1], texto: numero(l[1]) })));
    partes.splice(1, 0, g.caixa);
  }
  saida.replaceChildren(...partes);
}

// ---- Cópias

export async function telaCopias(alvo, p) {
  const [{ copias }, { ajustes }] = await Promise.all([ler(p, "copias"), ler(p, "saude")]);
  if (!alvo.isConnected) return;
  const recarregar = () => telaCopias(alvo, p).catch((e) => avisar(e.message, true));
  alvo.replaceChildren(el("section", { class: "bloco" },
    el("p", {}, "Uma cópia guarda o banco inteiro. O painel faz uma sozinho antes de apagar tabelas e colunas e antes de comandos SQL que mudam algo."),
    el("div", { class: "acoes" }, el("button", { type: "button", class: "botao principal", onclick: async () => { if (await mudar(p, { operacao: "copiar" }, "Cópia feita.")) recarregar(); } }, icone("copias"), "Fazer cópia agora")),
    el("label", { class: "linha" }, el("input", { type: "checkbox", checked: ajustes.copiaDiaria, disabled: !p.gerado, onchange: async (e) => {
      const { checked } = e.target;
      if (!(await executar(p, "vigia", { ajustes: { copiaDiaria: checked } }, checked ? "O painel vai fazer uma cópia por dia." : "A cópia diária parou."))) e.target.checked = !checked;
    } }), "Fazer uma cópia por dia, com o painel aberto"),
    copias.length ? tabela(["Quando", "Feita por", "Tamanho", "Ação"], copias.map((c) => [
      new Date(c.quando).toLocaleString("pt-BR"), c.automatica ? "Painel" : "Você", tamanho(c.tamanho),
      botao("Voltar para esta", async () => {
        if (await confirmar("Voltar para esta cópia?", "O banco fica como estava nessa hora. Antes, o painel guarda uma cópia de como ele está agora.", "Voltar o banco")
          && await mudar(p, { operacao: "restaurar", copia: c.nome }, "O banco voltou para a cópia.")) recarregar();
      }, "pequeno"),
    ])) : el("p", { class: "suave" }, "Nenhuma cópia ainda."),
    copias.length > 0 && el("p", { class: "suave" }, "As cópias ficam em dados/copias, na pasta gerada. Das feitas pelo painel, ficam as 20 mais novas.")));
}
