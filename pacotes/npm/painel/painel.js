// Página do painel: menu, busca e telas dos projetos e do computador.
import { $, avisar, baixar, botao, bloco, confirmar, el, hora, icone, lembrar, ler, numero, pedir, plural, tabela, tamanho, tempo } from "./base.js";
import { barras, linha, medidor, numerosDaLinha, numerosDosMinutos, pedidosPorMinuto, quadro } from "./graficos.js";
import { telaCodigo } from "./codigo.js";
import { telaAgenda, telaConselhos, telaFuncoes, telaVariaveis, telaVersoes } from "./telas.js";
import { telaDados } from "./dados.js";
import { telaIA } from "./ia.js";
import { telaHistorico, telaSaude, telaSite } from "./vigia.js";
import { telaCopias, telaMapa, telaSql, telaTabelas } from "./tabelas.js";

let dados = null;
const ocupados = new Set();
/** Funções que põem números novos na tela sem desenhar tudo de novo. */
let vivos = [];
const vivo = (f) => { vivos.push(f); };

/** Faz um pedido, mostra o resultado e impede dois cliques. */
async function fazer(id, rota, corpo, certo) {
  if (ocupados.has(id)) return false;
  ocupados.add(id);
  desenhar(true);
  try {
    const r = await pedir(rota, corpo);
    if (certo) avisar(typeof certo === "function" ? certo(r) : certo);
    return r;
  } catch (e) {
    avisar(e.message, true);
    return false;
  } finally {
    ocupados.delete(id);
    await atualizar(true);
  }
}
const agir = (p, acao, certo, extra = {}) => fazer(p.pasta, "/api/acao", { projeto: p.pasta, acao, ...extra }, certo);
const ligar = (p, acao = "compilar") => agir(p, acao, (r) => `${p.nome} está ligado em ${r.url}`);
const desligar = (p) => agir(p, "desligar", `${p.nome} foi desligado.`);
const desligarTudo = () => fazer("tudo", "/api/desligar-tudo", {}, "Todos os projetos foram desligados.");

const ESTADOS = { desligado: "Desligado", ligando: "Ligando", ligado: "Ligado", erro: "Com erro" };
const estado = (p) => el("span", { class: `estado ${p.estado}` }, ESTADOS[p.estado] + (p.estado === "ligado" && p.modo === "docker" ? " no Docker" : ""));
const graves = (p) => p.erros.filter((e) => e.severity === 1);
const MENU = {
  "Este projeto": { geral: "Resumo", conselhos: "Conselhos", codigo: "Código", versoes: "Versões", funcoes: "Funções", agenda: "Agenda" },
  Acompanhar: { saude: "Saúde", registros: "Registros", historico: "Histórico" },
  "Banco de dados": { tabelas: "Tabelas", mapa: "Mapa do banco", sql: "SQL", copias: "Cópias" },
  "Dados e IA": { dados: "Dados e treino", ia: "IA" },
  Ajustes: { site: "Site", variaveis: "Variáveis", configuracoes: "Configurações" },
};
const ABAS = Object.assign({}, ...Object.values(MENU));
const SOBRE = {
  saude: "Ver se está no ar, alertas e erros.", historico: "Ver o que foi feito e quando.", site: "Redirecionar, avisar manutenção e mudar a página de erro.",
  conselhos: "Ver o que vale a pena arrumar.", codigo: "Escrever e salvar os arquivos .ptg.", versoes: "Voltar o código para antes.", funcoes: "Testar APIs e webhooks.", agenda: "Chamar funções na hora marcada.",
  tabelas: "Ver, criar e mudar tabelas e linhas.", mapa: "Ver como as tabelas se ligam.", sql: "Fazer perguntas ao banco.", copias: "Guardar e voltar o banco.",
  dados: "Buscar e limpar tabelas e treinar modelos.", ia: "Escolher a IA e o que pode sair do computador.", registros: "Ver pedidos, mensagens e erros.", variaveis: "Guardar senhas e valores fora do código.", configuracoes: "Mudar aparência, porta e senha.",
};
const GERAIS = { inicio: "Visão geral", projetos: "Projetos", computador: "Computador", instalar: "Instalar" };
const rotaDe = (p, aba = "geral", mais = "") => `#projeto/${encodeURIComponent(p.pasta)}/${aba}${mais && `/${encodeURIComponent(mais)}`}`;

/** Lê o endereço da página: qual tela, qual projeto e qual tabela. */
function rota() {
  const [nome, pasta = "", aba, mais = ""] = location.hash.slice(1).split("/");
  const p = nome === "projeto" && dados.projetos.find((x) => x.pasta === decodeURIComponent(pasta));
  if (p) return { p, aba: Object.hasOwn(ABAS, aba) ? aba : "geral", mais: decodeURIComponent(mais) };
  return { aba: Object.hasOwn(GERAIS, nome) ? nome : "inicio" };
}
/** Projeto do seletor: o da página, o último usado, um ligado ou o primeiro. */
const escolhido = () => rota().p ?? dados.projetos.find((p) => p.pasta === lembrar.ler("projeto")) ?? dados.projetos.find((p) => p.estado === "ligado") ?? dados.projetos[0];

const cartao = (nome, valor, detalhe) => {
  const v = el("strong", {});
  const d = el("span", { class: "suave" });
  vivo(() => { v.replaceChildren(valor()); d.replaceChildren(detalhe?.() ?? ""); });
  return el("div", { class: "cartao" }, el("span", {}, nome), v, d);
};
const item = (nome, valor) => el("div", {}, el("dt", {}, nome), el("dd", {}, valor));
/** Põe um gráfico na tela e o mantém atualizado. */
const vivoEm = (g, valor) => { vivo(() => g.mostrar(valor())); return g.caixa; };
const doProjeto = (p) => dados.projetos.find((x) => x.pasta === p.pasta) ?? p;
const soma = (lista) => lista.reduce((s, n) => s + n, 0);
const naHora = (minutos) => minutos.filter((m) => m.minuto > Date.now() / 60_000 - 60);
const totalDe = (minutos) => soma(minutos.map((m) => m.certos + m.erros));
const errosDe = (minutos) => soma(minutos.map((m) => m.erros));
function juntar(listas) {
  const por = new Map();
  for (const m of listas.flat()) {
    const junto = por.get(m.minuto) ?? { minuto: m.minuto, certos: 0, erros: 0 };
    junto.certos += m.certos; junto.erros += m.erros;
    por.set(m.minuto, junto);
  }
  return [...por.values()].sort((a, b) => a.minuto - b.minuto);
}

function botoesDe(p, pequeno = "") {
  const espera = ocupados.has(p.pasta) || p.estado === "ligando";
  return el("div", { class: "acoes" },
    p.url && el("a", { class: `botao ${pequeno}`, href: p.url, target: "_blank", rel: "noopener" }, "Abrir página"),
    botao(espera ? "Compilando…" : "Compilar", () => ligar(p), `principal ${pequeno}`, espera),
    botao("Desligar", () => desligar(p), pequeno, espera || p.estado === "desligado"));
}

// ---- Telas gerais

const semProjetos = () => bloco("Nenhum projeto nesta pasta", el("p", {}, "Escolha outra pasta em ", el("a", { href: "#projetos" }, "Projetos"), " ou crie um projeto no terminal:"), el("code", {}, "ptg novo meu-projeto"));
const faltaInstalar = () => {
  const faltam = dados.programas.filter((p) => !p.instalado && ["node", "wsl"].includes(p.id));
  return faltam.length > 0 && el("p", { class: "bloco alerta" }, `Falta instalar: ${faltam.map((f) => f.nome).join(", ")}. `, el("a", { href: "#instalar" }, "Abrir Instalar"));
};
const listaDeProjetos = () => tabela(["Projeto", "Estado", "Erros", "Ações"], dados.projetos.map((p) => [
  el("a", { href: rotaDe(p) }, p.nome), el("span", { class: "acoes" }, estado(p), p.alertas.length > 0 && el("a", { class: "falha", href: rotaDe(p, "saude") }, plural(p.alertas.length, "alerta", "alertas"))), graves(p).length ? plural(graves(p).length, "erro", "erros") : "Nenhum", botoesDe(p, "pequeno")]));
const graficoDe = (nome, chave) => vivoEm(quadro(nome, "Em uso nos últimos 10 minutos", linha(nome), numerosDaLinha), () => dados.amostras.map((a) => ({ quando: a.quando, valor: a[chave] })));
const graficoDePedidos = (minutos, legenda) => vivoEm(quadro("Pedidos por minuto", legenda, pedidosPorMinuto("Pedidos por minuto"), numerosDosMinutos), () => naHora(minutos()));

function telaInicio() {
  const todos = () => naHora(juntar(dados.projetos.map((p) => p.minutos)));
  return [
    faltaInstalar(),
    el("div", { class: "cartoes" },
      cartao("Projetos ligados", () => numero(dados.projetos.filter((p) => p.estado === "ligado").length), () => `de ${numero(dados.projetos.length)}`),
      cartao("Erros no código", () => numero(soma(dados.projetos.map((p) => graves(p).length))), () => "na última compilação"),
      cartao("Pedidos", () => numero(totalDe(todos())), () => `na última hora, ${numero(errosDe(todos()))} com erro`),
      cartao("Espaço dos projetos", () => tamanho(soma(dados.projetos.map((p) => p.tamanho))), () => `${tamanho(dados.maquina.disco.livre)} livres no disco`)),
    el("div", { class: "lado" },
      el("div", { class: "pilha" },
        dados.projetos.length ? bloco("Projetos", listaDeProjetos()) : semProjetos(),
        graficoDePedidos(todos, "Todos os projetos ligados pelo painel, sem Docker"),
        dados.projetos.length > 1 && vivoEm(quadro("Tamanho por projeto", null, barras()), () => dados.projetos.map((p) => ({ nome: p.nome, valor: p.tamanho, texto: tamanho(p.tamanho) })))),
      el("div", { class: "pilha" }, graficoDe("Processador", "cpu"), graficoDe("Memória", "memoria"),
        bloco("Informações", el("dl", { class: "coluna" }, item("Computador", dados.maquina.nome), item("Sistema", dados.maquina.sistema), item("Pasta", dados.pasta),
          item("Docker", dados.docker.ligado ? "Ligado" : dados.docker.instalado ? "Desligado" : "Não instalado"))))),
  ];
}

function telaProjetos() {
  const campo = el("input", { id: "campo-pasta", value: dados.pasta, spellcheck: "false" });
  return [
    faltaInstalar(),
    el("form", { class: "bloco pasta", onsubmit: (e) => { e.preventDefault(); fazer("pasta", "/api/pasta", { pasta: campo.value }); } },
      el("label", {}, "Pasta dos projetos", campo),
      el("button", { class: "botao" }, "Usar esta pasta"),
      botao("Escolher pasta…", () => fazer("pasta", "/api/escolher", {}), "", ocupados.has("pasta"))),
    dados.projetos.length ? el("section", { class: "bloco" }, listaDeProjetos()) : semProjetos(),
  ];
}

function telaComputador() {
  const { maquina: m, docker: d } = dados;
  const mudando = ocupados.has("docker") || d.mudando;
  const uso = (nome, qual) => vivoEm(medidor(nome), () => {
    const { livre, total } = dados.maquina[qual];
    return { parte: total ? 1 - livre / total : 0, texto: `${tamanho(total - livre)} de ${tamanho(total)}` };
  });
  const ligado = el("span");
  vivo(() => { ligado.textContent = tempo(dados.maquina.ligadaHa); });
  return [
    el("section", { class: "bloco medidores" },
      vivoEm(medidor("Processador"), () => ({ parte: dados.maquina.usoCpu / 100, texto: plural(m.nucleos, "núcleo", "núcleos") })), uso("Memória", "memoria"), uso("Disco", "disco")),
    el("div", { class: "metades" }, graficoDe("Processador", "cpu"), graficoDe("Memória", "memoria")),
    bloco("Sobre este computador", el("dl", {}, item("Nome", m.nome), item("Sistema", `${m.sistema} (${m.arquitetura})`), item("Processador", m.cpu), item("Ligado há", ligado))),
    el("section", { class: "bloco" },
      el("div", { class: "cabeca" }, el("h2", {}, "Docker"), el("span", { class: `estado ${mudando ? "ligando" : d.ligado ? "ligado" : "desligado"}` }, mudando ? "Mudando" : !d.instalado ? "Não instalado" : d.ligado ? "Ligado" : "Desligado")),
      el("p", { class: "suave" }, "Só é preciso para os projetos que você liga com Docker."),
      el("div", { class: "acoes" },
        botao("Ligar Docker", () => fazer("docker", "/api/docker", { ligar: true }, "O Docker está ligado."), "", mudando || d.ligado || !d.instalado),
        botao("Desligar Docker", async () => {
          if (await confirmar("Desligar o Docker?", "Todos os contêineres deste computador param, inclusive os de outros programas.", "Desligar Docker")) fazer("docker", "/api/docker", { ligar: false }, "O Docker está desligado.");
        }, "", mudando || !d.ligado))),
    bloco("Fechar o painel", el("p", {}, "Desliga todos os projetos e fecha o painel."), el("div", { class: "acoes" }, botao("Fechar painel", fechar))),
  ];
}

async function fechar() {
  try {
    await pedir("/api/fechar", {});
    clearInterval(relogio);
    document.body.replaceChildren(el("main", { class: "fim" }, el("h1", {}, "Painel fechado"), el("p", {}, "Tudo foi desligado. Você pode fechar esta página.")));
  } catch (e) { avisar(e.message, true); }
}

function telaInstalar() {
  const { programas } = dados;
  if (!dados.windows) return [
    el("section", { class: "bloco" }, el("p", {}, "Baixe na página oficial de cada programa. O painel não instala nada sozinho neste sistema."),
      programas.length ? programas.map((p) => el("p", {}, el("strong", {}, p.nome), ` · ${p.instalado ? `instalado ${p.versao}` : p.antigo ? `versão antiga (${p.versao})` : "falta instalar"} · `, el("a", { href: p.site, target: "_blank", rel: "noreferrer" }, "Página oficial"), el("br"), el("span", { class: "suave" }, p.motivo))) : "Procurando programas…",
      el("div", { class: "acoes" }, botao("Procurar de novo", () => fazer("instalar", "/api/programas", {}, "Lista atualizada."), "", ocupados.has("instalar")))),
    bloco("Remover a linguagem", el("p", {}, "Rode estes comandos no terminal. Seus projetos não são apagados."),
      el("code", {}, "npm uninstall -g portugues-lang"), el("code", {}, "code --uninstall-extension portugues-lang.portugues-lang-vscode")),
  ];
  return [
    el("form", { class: "bloco", onsubmit: async (e) => {
      e.preventDefault();
      const itens = new FormData(e.target).getAll("itens");
      if (!itens.length) return avisar("Marque pelo menos um programa.", true);
      const nomes = programas.filter((p) => itens.includes(p.id)).map((p) => p.nome).join(", ");
      if (await confirmar("Abrir o PowerShell como administrador?", `O Windows vai pedir sua permissão. Depois, a janela pergunta antes de instalar cada programa: ${nomes}.`, "Abrir como administrador", "principal")) {
        fazer("instalar", "/api/instalar", { itens }, "Continue na janela azul do PowerShell.");
      }
    } },
    programas.length ? programas.map((p) => el("label", { class: "linha" },
      el("input", { type: "checkbox", name: "itens", value: p.id, disabled: p.instalado || !dados.windows, checked: !p.instalado && ["node", "wsl"].includes(p.id) }),
      el("span", {}, el("strong", {}, p.nome), ` · ${p.instalado ? `instalado ${p.versao}` : p.antigo ? `versão antiga (${p.versao})` : "falta instalar"}`, el("br"), el("span", { class: "suave" }, p.motivo)))) : "Procurando programas…",
    el("div", { class: "acoes" },
      el("button", { class: "botao principal", disabled: !dados.windows || programas.every((p) => p.instalado) }, "Instalar marcados"),
      botao("Procurar de novo", () => fazer("instalar", "/api/programas", {}, "Lista atualizada."), "", ocupados.has("instalar")))),
    bloco("Remover a linguagem", el("p", {}, "Rode estes comandos no terminal. Seus projetos não são apagados."),
      el("code", {}, "npm uninstall -g portugues-lang"), el("code", {}, "code --uninstall-extension portugues-lang.portugues-lang-vscode")),
  ];
}

// ---- Telas do projeto

const tile = (nome, texto, desenho, props) => el(props.href ? "a" : "button", { class: "ferramenta", type: props.href ? null : "button", ...props }, icone(desenho), el("span", {}, el("strong", {}, nome), el("span", { class: "suave" }, texto)));

function telaGeral(p) {
  const espera = ocupados.has(p.pasta) || p.estado === "ligando";
  const nomes = { programa: ["programa", "programas"], web: ["página", "páginas"], api: ["API", "APIs"], webhook: ["webhook", "webhooks"], mcp: ["MCP", "MCPs"] };
  const eu = () => doProjeto(p);
  const banco = quadro("Linhas por tabela", null, barras());
  const lugarDoBanco = el("div", {}, banco.caixa);
  let lido = null;
  let noBanco = null;
  vivo(() => {
    // O banco só muda por um pedido ou por este painel.
    if (lido === eu().pedidos) return;
    lido = eu().pedidos;
    ler(p, "esquema").then(({ tabelas, tamanho: bytes }) => {
      noBanco = { tabelas, bytes };
      lugarDoBanco.replaceChildren(tabelas.length ? banco.caixa : bloco("Linhas por tabela", el("p", { class: "suave" }, "O banco está vazio. Ele nasce quando o programa usa guarde.")));
      banco.mostrar(tabelas.map((t) => ({ nome: t.nome, valor: t.linhas, texto: numero(t.linhas) })));
      vivos.forEach((f) => f());
    }).catch(() => {});
  });
  const enderecos = quadro("Endereços mais pedidos", "Nos últimos 1.000 registros", barras());
  const lugarDosEnderecos = el("div", { hidden: true }, enderecos.caixa);
  let contados = null;
  vivo(() => {
    if (contados === eu().pedidos) return;
    contados = eu().pedidos;
    ler(p, "registros").then(({ linhas }) => {
      const vezes = new Map();
      for (const r of linhas) if (r.tipo === "pedido") vezes.set(r.caminho, (vezes.get(r.caminho) ?? 0) + 1);
      lugarDosEnderecos.hidden = !vezes.size;
      enderecos.mostrar([...vezes].sort((a, b) => b[1] - a[1]).slice(0, 8).map(([caminho, n]) => { let nome = caminho; try { nome = decodeURIComponent(caminho); } catch { /* endereço quebrado */ } return { nome, valor: n, texto: numero(n) }; }));
    }).catch(() => {});
  });
  return [
    p.alertas.length > 0 && el("p", { class: "bloco alerta" }, p.alertas.map((a) => `${a.texto}. `), el("a", { href: rotaDe(p, "saude") }, "Abrir Saúde")),
    p.erros.length > 0 && bloco("O que corrigir", el("ul", { class: "erros" }, p.erros.map((e) => el("li", {}, `${e.file}, linha ${e.range.start.line + 1}: ${e.message.replace(" | ", " ")} (${e.code})`)))),
    el("div", { class: "cartoes" },
      cartao("Pedidos", () => numero(totalDe(naHora(eu().minutos))), () => `na última hora, ${numero(errosDe(naHora(eu().minutos)))} com erro`),
      cartao("Ligado há", () => (eu().desde ? tempo((Date.now() - eu().desde) / 1000) : "—"), () => (eu().url ? el("a", { href: eu().url, target: "_blank", rel: "noopener" }, eu().url) : ESTADOS[eu().estado])),
      cartao("Banco de dados", () => (noBanco ? plural(soma(noBanco.tabelas.map((t) => t.linhas)), "linha", "linhas") : "…"), () => (noBanco ? `${plural(noBanco.tabelas.length, "tabela", "tabelas")}, ${tamanho(noBanco.bytes)}` : "")),
      cartao("Tamanho", () => tamanho(eu().tamanho), () => plural(eu().arquivos, "arquivo .ptg", "arquivos .ptg"))),
    el("div", { class: "metades" }, graficoDePedidos(() => eu().minutos, p.modo === "docker" ? "No Docker, os pedidos não são contados" : "Desde que o painel foi ligado"), lugarDoBanco),
    lugarDosEnderecos,
    bloco("Ferramentas", el("div", { class: "ferramentas" },
      Object.entries(SOBRE).map(([aba, texto]) => tile(ABAS[aba], texto, aba, { href: rotaDe(p, aba) })),
      tile("Abrir pasta", "Ver os arquivos gerados.", "pasta", { onclick: () => agir(p, "abrir"), disabled: !p.gerado }),
      tile("Compilar com Docker", dados.docker.ligado ? "Ligar dentro de um contêiner." : "Ligue o Docker em Computador.", "docker", { onclick: () => ligar(p, "docker"), disabled: espera || !dados.docker.ligado }),
      p.pacotes > 0 && tile("Instalar pacotes", p.faltamPacotes ? "Faltam pacotes do npm." : "Baixar de novo os pacotes do npm.", "instalar", { disabled: espera, onclick: async () => {
        if (await confirmar("Instalar pacotes?", `O npm vai baixar da internet os pacotes de ${p.nome}.`, "Instalar", "principal")) agir(p, "pacotes", "Pacotes instalados.");
      } }))),
    bloco("Informações", el("dl", {}, item("Arquivos .ptg", Object.entries(p.tipos).filter(([, n]) => n).map(([t, n]) => plural(n, ...nomes[t])).join(", ")), item("Pacotes do npm", numero(p.pacotes)), item("Pasta", p.pasta)),
      el("div", { class: "acoes" }, botao("Desinstalar", async () => {
        if (await confirmar(`Desinstalar ${p.nome}?`, `A pasta ${p.saida} vai para a Lixeira, com o banco de dados, as cópias, as versões, as variáveis e a agenda. Seus arquivos .ptg não são apagados.`, "Desinstalar")) {
          agir(p, "desinstalar", `${p.nome} foi desinstalado. Os arquivos .ptg continuam na pasta.`);
        }
      }, "perigo", espera || !p.gerado))),
  ];
}

function telaConfiguracoes(p) {
  const nomes = { cor: "Cor", tema: "Tema", fonte: "Fonte", tamanho: "Tamanho do texto", animacoes: "Animações" };
  const opcoes = { cor: ["azul", "verde", "rosa", "roxo", "laranja"], tema: ["auto", "claro", "escuro"], fonte: ["sistema", "leitura", "codigo"], tamanho: ["normal", "grande"], animacoes: ["sim", "nao"] };
  const rotulos = { auto: "igual ao computador", codigo: "código", nao: "não" };
  return [el("form", { class: "bloco", onsubmit: (e) => {
    e.preventDefault();
    const f = Object.fromEntries(new FormData(e.target));
    agir(p, "configurar", "Configurações salvas.", { aparencia: f, porta: f.porta ?? p.porta, segredo: f.segredo === "on" });
  } },
  el("h2", {}, "Aparência das páginas"),
  p.configuravel
    ? el("div", { class: "campos" }, Object.entries(opcoes).map(([c, lista]) => el("label", {}, nomes[c], el("select", { name: c, value: p.aparencia[c] }, lista.map((o) => el("option", { value: o }, rotulos[o] ?? o))))))
    : el("p", { class: "suave" }, "Este projeto não tem o arquivo portugues.toml. Crie um para mudar a aparência."),
  el("h2", {}, "Servidor"),
  p.gerado
    ? el("div", { class: "campos" },
        el("label", {}, "Porta", el("input", { name: "porta", type: "number", min: 1024, max: 65535, required: true, value: p.porta })),
        el("label", { class: "linha" }, el("input", { type: "checkbox", name: "segredo" }), p.segredo ? "Trocar a senha dos webhooks por uma nova" : "Criar uma senha para os webhooks"))
    : el("p", { class: "suave" }, "Compile o projeto uma vez para mudar a porta."),
  el("div", { class: "acoes" }, el("button", { class: "botao principal", disabled: !p.configuravel && !p.gerado }, "Salvar")))];
}

let filtro = { tipo: "", texto: "" };
let aberto = null;
function telaRegistros(p) {
  const TIPOS = { pedido: "Pedidos", mensagem: "Mensagens", erro: "Erros" };
  const lista = el("div", { class: "registros", role: "group", "aria-label": "Registros", tabindex: 0 });
  const detalhes = el("section", { class: "bloco", hidden: true });
  const comErro = (r) => r.tipo === "erro" || r.codigo >= 400;
  let todos = [];
  let antes = "";
  const mostrar = () => {
    const texto = filtro.texto.toLowerCase();
    const vistos = todos.filter((r) => (!filtro.tipo || (filtro.tipo === "erro" ? comErro(r) : r.tipo === filtro.tipo))
      && (!texto || `${r.codigo ?? ""} ${r.metodo ?? ""} ${r.caminho ?? ""} ${r.texto ?? ""}`.toLowerCase().includes(texto))).slice(-300).reverse();
    const chave = `${filtro.tipo}|${texto}|${aberto}|${vistos.length}|${vistos[0]?.n}`;
    if (chave === antes) return;
    antes = chave;
    const foco = document.activeElement?.dataset?.n;
    const topo = lista.scrollTop;
    lista.replaceChildren(...(vistos.length ? vistos.map((r) => el("button", { type: "button", class: comErro(r) ? "ruim" : "", "data-n": r.n, "aria-current": r.n === aberto && "true", onclick: () => { aberto = r.n; mostrar(); } },
      el("time", {}, hora(r.quando)), el("span", { class: "codigo" }, r.codigo ?? (r.tipo === "erro" ? "erro" : "info")), el("span", {}, r.tipo === "pedido" ? `${r.metodo} ${r.caminho}` : r.texto)))
      : [el("p", { class: "suave" }, todos.length ? "Nada encontrado com esse filtro." : "Nada aconteceu ainda. Aperte Compilar.")]));
    lista.scrollTop = topo;
    if (foco) lista.querySelector(`[data-n="${foco}"]`)?.focus({ preventScroll: true });
    const r = todos.find((x) => x.n === aberto);
    detalhes.hidden = !r;
    if (r) {
      detalhes.replaceChildren(el("div", { class: "cabeca" }, el("h2", {}, "Detalhes"), botao("Fechar", () => { aberto = null; mostrar(); }, "pequeno")),
        el("dl", { class: "coluna" }, item("Quando", new Date(r.quando).toLocaleString("pt-BR")), item("Tipo", comErro(r) && r.tipo === "pedido" ? "Pedido com erro" : { pedido: "Pedido", mensagem: "Mensagem", erro: "Erro" }[r.tipo]),
          r.tipo === "pedido" ? [item("Código", String(r.codigo)), item("Método", r.metodo), item("Caminho", r.caminho), item("Tempo", `${numero(r.ms)} ms`)] : item("Texto", r.texto)));
    }
  };
  vivo(() => ler(p, "registros").then(({ linhas }) => { todos = linhas; if (lista.isConnected) mostrar(); }).catch((e) => avisar(e.message, true)));
  return [
    graficoDePedidos(() => doProjeto(p).minutos, p.modo === "docker" ? "No Docker, os pedidos não são contados" : null),
    el("section", { class: "bloco" },
      el("div", { class: "barra-de-uso" },
        el("input", { type: "search", placeholder: "Procurar nos registros", "aria-label": "Procurar nos registros", value: filtro.texto, oninput: (e) => { filtro.texto = e.target.value; mostrar(); } }),
        el("select", { "aria-label": "Tipo de registro", value: filtro.tipo, onchange: (e) => { filtro.tipo = e.target.value; mostrar(); } }, el("option", { value: "" }, "Todos os tipos"), Object.entries(TIPOS).map(([v, t]) => el("option", { value: v }, t))),
        botao("Baixar CSV", () => baixar("registros.csv", [["quando", "tipo", "codigo", "metodo", "caminho", "ms", "texto"], ...todos.map((r) => [new Date(r.quando).toISOString(), r.tipo, r.codigo, r.metodo, r.caminho, r.ms, r.texto])]))),
      el("div", { class: "com-detalhes" }, lista, detalhes)),
  ];
}

const TELAS = { inicio: telaInicio, projetos: telaProjetos, computador: telaComputador, instalar: telaInstalar, geral: telaGeral, registros: telaRegistros, configuracoes: telaConfiguracoes };
/** Telas que leem algo do servidor antes de aparecer. */
const COM_LEITURA = {
  tabelas: (alvo, r) => telaTabelas(alvo, r.p, r.mais), mapa: (alvo, r) => telaMapa(alvo, r.p, (t) => rotaDe(r.p, "tabelas", t)),
  sql: (alvo, r) => telaSql(alvo, r.p), copias: (alvo, r) => telaCopias(alvo, r.p),
  saude: (alvo, r) => telaSaude(alvo, r.p, (f) => { vivo(f); f(); }), site: (alvo, r) => telaSite(alvo, r.p), historico: (alvo, r) => telaHistorico(alvo, r.p),
  conselhos: (alvo, r) => telaConselhos(alvo, r.p, (aba) => rotaDe(r.p, aba)), codigo: (alvo, r) => telaCodigo(alvo, r.p, r.mais, (nome) => rotaDe(r.p, "codigo", nome)),
  funcoes: (alvo, r) => telaFuncoes(alvo, r.p, () => ligar(r.p)), agenda: (alvo, r) => telaAgenda(alvo, r.p),
  versoes: (alvo, r) => telaVersoes(alvo, r.p), variaveis: (alvo, r) => telaVariaveis(alvo, r.p), ia: (alvo, r) => telaIA(alvo, r.p),
  dados: (alvo, r) => telaDados(alvo, r.p),
};

/** O que faz cada tela mudar de forma. Números que só crescem ficam em `vivos`. */
function chaveDaTela({ p, aba }) {
  const curto = (x) => [x.alertas.length, x.pasta, x.nome, x.estado, x.modo, x.url, x.gerado, graves(x).length, ocupados.has(x.pasta)];
  if (["funcoes", "agenda", "conselhos"].includes(aba)) return [p.gerado, p.url];
  if (p && Object.hasOwn(COM_LEITURA, aba)) return [p.gerado];
  if (aba === "configuracoes") return [p.gerado, p.configuravel, p.porta, p.segredo, p.aparencia];
  if (aba === "registros") return [p.modo];
  if (p) return [curto(p), p.alertas, p.erros, p.arquivos, p.pacotes, p.faltamPacotes, dados.docker];
  if (aba === "instalar") return [dados.programas, ocupados.has("instalar")];
  if (aba === "computador") return [dados.docker, ocupados.has("docker")];
  return [dados.pasta, dados.projetos.map(curto), dados.programas, dados.docker, ocupados.has("pasta")];
}

const FOCAVEIS = "a,button,input,select,textarea,summary";
/** Troca o conteúdo e devolve o foco ao mesmo lugar. */
function trocar(alvo, filhos) {
  const foco = alvo.contains(document.activeElement) ? [...alvo.querySelectorAll(FOCAVEIS)].indexOf(document.activeElement) : -1;
  alvo.replaceChildren(...filhos.filter(Boolean));
  if (foco >= 0) alvo.querySelectorAll(FOCAVEIS)[foco]?.focus({ preventScroll: true });
}

const desenhos = {};
/** Redesenha uma parte só quando ela muda. */
function parte(nome, chave, alvo, montar) {
  const nova = JSON.stringify(chave);
  if (desenhos[nome] === nova) return false;
  desenhos[nome] = nova;
  const filhos = montar();
  if (filhos) trocar(alvo, filhos);
  return true;
}

let endereco = null;
function desenhar(forcar = false) {
  if (!dados) return;
  const r = rota();
  const atual = escolhido();
  if (r.p) lembrar.guardar("projeto", r.p.pasta);

  parte("seletor", [dados.projetos.map((p) => [p.pasta, p.nome, p.estado]), atual?.pasta], $("projeto-atual"), () => dados.projetos.map((p) => el("option", { value: p.pasta, selected: p === atual }, `${p.nome} · ${ESTADOS[p.estado].toLowerCase()}`)));
  $("seletor").hidden = !atual;
  parte("menu", [r.aba, r.p?.pasta, atual?.pasta], $("menu"), () => {
    const lugar = (href, aba, nome) => el("li", {}, el("a", { href, "aria-current": aba === r.aba && "page" }, icone(aba), nome));
    return [
      ...(atual ? Object.entries(MENU).flatMap(([grupo, abas]) => [el("h2", {}, grupo), el("ul", {}, Object.entries(abas).map(([aba, nome]) => lugar(rotaDe(atual, aba), aba, nome)))]) : []),
      el("h2", {}, "Servidor"), el("ul", {}, Object.entries(GERAIS).map(([aba, nome]) => lugar(`#${aba}`, aba, nome))),
    ];
  });
  const titulo = r.p ? ABAS[r.aba] : GERAIS[r.aba];
  parte("cabeca", [r.aba, r.p && [r.p.nome, r.p.estado, r.p.modo, r.p.url, ocupados.has(r.p.pasta)]], $("cabeca"), () => [
    el("div", {}, r.p && el("p", { class: "caminho" }, r.p.nome, estado(r.p)), el("h1", {}, titulo)), r.p && botoesDe(r.p)]);
  document.title = `${titulo}${r.p ? ` · ${r.p.nome}` : ""} · Português`;
  $("desligar-tudo").disabled = ocupados.has("tudo") || !dados.projetos.some((p) => p.estado !== "desligado");

  // Não apaga o que a pessoa está digitando, a menos que ela tenha mudado de página.
  const digitando = $("tela").contains(document.activeElement) && /INPUT|SELECT|TEXTAREA/.test(document.activeElement.tagName);
  if (endereco === location.hash && digitando && !forcar) return;
  endereco = location.hash;
  const nova = parte("tela", [r.aba, r.p?.pasta, r.mais, chaveDaTela(r)], $("tela"), () => {
    vivos = [];
    if (!Object.hasOwn(COM_LEITURA, r.aba)) return TELAS[r.aba](r.p);
    const alvo = el("div", { class: "pilha" }, "Lendo…");
    setTimeout(() => COM_LEITURA[r.aba](alvo, r).catch((e) => alvo.replaceChildren(el("p", { class: "bloco falha" }, e.message))));
    return [alvo];
  });
  if (nova) vivos.forEach((f) => f());
}

let lendo = false;
async function atualizar(forcar = false) {
  if (lendo && !forcar) return;
  lendo = true;
  try {
    dados = await pedir("/api/estado");
    desenhar(forcar);
    vivos.forEach((f) => f());
  } catch (e) {
    avisar(e.message, true);
  } finally {
    lendo = false;
  }
}

// ---- Busca: telas, projetos e ações

const simples = (t) => t.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase();
function procurar() {
  const texto = simples($("buscar").value.trim());
  const p = dados && escolhido();
  const itens = !texto || !dados ? [] : [
    ...(p ? Object.entries(ABAS).map(([aba, nome]) => [nome, `${p.nome}. ${SOBRE[aba] ?? "Números e gráficos do projeto."}`, rotaDe(p, aba)]) : []),
    ...Object.entries(GERAIS).map(([aba, nome]) => [nome, "Servidor", `#${aba}`]),
    ...dados.projetos.flatMap((x) => [[x.nome, `Projeto, ${ESTADOS[x.estado].toLowerCase()}`, rotaDe(x)], [`Compilar ${x.nome}`, "Ação", () => ligar(x)], ...(x.estado === "desligado" ? [] : [[`Desligar ${x.nome}`, "Ação", () => desligar(x)]])]),
    ["Docker", "Ligar ou desligar em Computador", "#computador"],
  ].filter(([nome, sobre]) => simples(`${nome} ${sobre}`).includes(texto)).slice(0, 8);
  const sair = () => { $("buscar").value = ""; procurar(); };
  $("achados").hidden = !texto;
  $("achados").replaceChildren(...(itens.length ? itens.map(([nome, sobre, alvo]) => el("li", {}, typeof alvo === "string"
    ? el("a", { href: alvo, onclick: sair }, nome, el("small", {}, sobre))
    : el("button", { type: "button", onclick: () => { sair(); alvo(); } }, nome, el("small", {}, sobre)))) : [el("li", {}, "Nada encontrado.")]));
}
$("buscar").addEventListener("input", procurar);
$("busca").addEventListener("keydown", (e) => {
  const itens = [...$("achados").querySelectorAll("a,button")];
  const onde = itens.indexOf(document.activeElement);
  if (e.key === "Escape") { $("buscar").value = ""; procurar(); $("buscar").focus(); }
  else if (e.key === "Enter" && onde < 0) itens[0]?.click();
  else if (e.key === "ArrowDown") itens[Math.min(onde + 1, itens.length - 1)]?.focus();
  else if (e.key === "ArrowUp") (onde <= 0 ? $("buscar") : itens[onde - 1]).focus();
  else return;
  e.preventDefault();
});
$("busca").addEventListener("focusout", (e) => { if (!$("busca").contains(e.relatedTarget)) $("achados").hidden = true; });
$("buscar").addEventListener("focus", procurar);

// ---- Menu, tema e teclado

const menu = (abrir) => { $("lateral").classList.toggle("aberta", abrir); $("abrir-menu").setAttribute("aria-expanded", String(abrir)); };
$("abrir-menu").addEventListener("click", () => menu(!$("lateral").classList.contains("aberta")));
addEventListener("keydown", (e) => {
  if (e.key === "Escape" && $("lateral")?.classList.contains("aberta")) { menu(false); $("abrir-menu").focus(); }
  if (e.key === "/" && !/INPUT|SELECT|TEXTAREA/.test(document.activeElement.tagName) && !document.querySelector("dialog[open]")) { e.preventDefault(); $("buscar")?.focus(); }
});
document.addEventListener("pointerdown", (e) => { if (!e.target.closest("#lateral,#abrir-menu")) menu(false); });
$("projeto-atual").addEventListener("change", (e) => {
  const p = dados.projetos.find((x) => x.pasta === e.target.value);
  if (p) location.hash = rotaDe(p, rota().p ? rota().aba : "geral");
});
const pintar = (tema) => { if (tema) document.documentElement.dataset.tema = tema; else delete document.documentElement.dataset.tema; };
$("tema").value = lembrar.ler("tema", "");
pintar($("tema").value);
$("tema").addEventListener("change", (e) => { lembrar.guardar("tema", e.target.value); pintar(e.target.value); });
$("desligar-tudo").addEventListener("click", desligarTudo);
document.querySelector(".pular").addEventListener("click", (e) => { e.preventDefault(); $("tela").focus(); });
addEventListener("hashchange", () => { menu(false); aberto = null; desenhar(true); $("tela").focus({ preventScroll: true }); scrollTo(0, 0); });
const relogio = setInterval(() => { if (!document.hidden) atualizar(); }, 2000);
atualizar();
