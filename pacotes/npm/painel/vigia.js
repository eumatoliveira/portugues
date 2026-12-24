// Telas Saúde, Site e Histórico.
import { avisar, baixar, bloco, botao, confirmar, el, executar, hora, janela, ler, numero, pedir, plural, tabela, tamanho } from "./base.js";
import { barras } from "./graficos.js";

const suave = (texto) => el("p", { class: "suave" }, texto);
const rotulo = (texto, campo) => el("label", {}, texto, campo);
const marca = (nome, texto, checked) => el("label", { class: "linha" }, el("input", { type: "checkbox", name: nome, checked }), texto);
const diaHora = (ms) => `${new Date(ms).toLocaleDateString("pt-BR")}, ${hora(ms)}`;

// ---- Saúde

export async function telaSaude(alvo, p, aoVivo) {
  const [{ ajustes }, { pastas }, { linhas }] = await Promise.all([ler(p, "saude"), ler(p, "espaco"), ler(p, "registros")]);
  if (!alvo.isConnected) return;
  const agora = el("div", { class: "pilha", role: "status" });
  const tiras = el("ol", { class: "tiras", "aria-label": "Últimas conferências, da mais antiga para a mais nova" });
  const resumo = el("p", { class: "suave" });
  aoVivo(() => ler(p, "saude").then(({ saude, alertas, ligado, ajustes: a }) => {
    const ultima = saude.at(-1);
    const [classe, texto] = !a.ativa ? ["desligado", "O vigia está parado"] : alertas.length ? ["erro", plural(alertas.length, "alerta aberto", "alertas abertos")] : !ligado ? ["desligado", "O projeto está desligado"] : !ultima ? ["ligando", "Conferindo"] : ultima.certo ? ["ligado", "Tudo certo"] : ["erro", "A última conferência falhou"];
    agora.replaceChildren(el("strong", { class: `estado ${classe}` }, texto), ...alertas.map((x) => el("p", { class: "falha" }, `${x.texto}. Desde ${hora(x.desde, false)}.`)));
    tiras.replaceChildren(...saude.slice(-60).map((s) => el("li", { class: s.certo ? "" : "ruim", title: `${hora(s.quando)}: ${s.certo ? "certo" : "falhou"}, ${s.texto ?? `código ${s.codigo}, ${s.ms} ms`}` }, el("span", { class: "so-leitor" }, `${hora(s.quando)} ${s.certo ? "certo" : "falhou"}`))));
    const certas = saude.filter((s) => s.certo).length;
    resumo.textContent = saude.length ? `${numero(Math.round((certas / saude.length) * 100))}% das últimas ${plural(saude.length, "conferência deu certo", "conferências deram certo")}. Barra baixa e vermelha: falhou. Última: ${ultima.texto ?? `${numero(ultima.ms)} ms`}.` : "Nenhuma conferência ainda.";
  }).catch(() => {}));

  // Mensagens iguais, mudando só os números, são o mesmo erro.
  const grupos = new Map();
  for (const r of linhas) {
    if (r.tipo === "mensagem" || (r.tipo === "pedido" && r.codigo < 400) || (r.tipo === "erro" && /^\s+at |^\s*[{}^]/.test(r.texto))) continue;
    const nome = r.tipo === "pedido" ? `${r.codigo} em ${r.metodo} ${r.caminho}` : r.texto;
    const chave = r.tipo === "pedido" ? nome : nome.replace(/\d+/g, "#");
    const g = grupos.get(chave) ?? { nome, vezes: 0 };
    Object.assign(g, { vezes: g.vezes + 1, quando: r.quando });
    grupos.set(chave, g);
  }
  const erros = [...grupos.values()].sort((a, b) => b.vezes - a.vezes).slice(0, 20);
  const disco = barras();
  disco.mostrar(pastas.map((x) => ({ nome: x.nome, valor: x.tamanho, texto: tamanho(x.tamanho) })));

  alvo.replaceChildren(
    el("section", { class: "bloco" }, el("h2", {}, "Agora"), agora, tiras, resumo),
    bloco("Erros agrupados", erros.length ? tabela(["Erro", "Vezes", "Última vez"], erros.map((e) => [e.nome, numero(e.vezes), diaHora(e.quando)])) : suave("Nenhum erro nos últimos 1.000 registros.")),
    el("form", { class: "bloco", onsubmit: async (e) => {
      e.preventDefault();
      const f = new FormData(e.target);
      const novos = { ativa: f.has("ativa"), religar: f.has("religar"), caminho: f.get("caminho").trim(), segundos: Number(f.get("segundos")), falhas: Number(f.get("falhas")), lento: Number(f.get("lento")) };
      await executar(p, "vigia", { ajustes: novos }, "Vigia salvo.");
    } },
    el("h2", {}, "Vigia"),
    marca("ativa", "Conferir o projeto e abrir alertas", ajustes.ativa),
    marca("religar", "Ligar de novo se ele parar (até 3 vezes em 10 minutos)", ajustes.religar),
    el("div", { class: "campos" },
      rotulo("Endereço que ele confere", el("input", { name: "caminho", required: true, value: ajustes.caminho })),
      rotulo("Conferir a cada (segundos)", el("input", { name: "segundos", type: "number", min: 5, max: 3600, required: true, value: ajustes.segundos })),
      rotulo("Alerta se falharem (% dos pedidos)", el("input", { name: "falhas", type: "number", min: 1, max: 100, required: true, value: ajustes.falhas })),
      rotulo("Alerta se demorar (milissegundos)", el("input", { name: "lento", type: "number", min: 50, max: 60000, required: true, value: ajustes.lento }))),
    el("div", { class: "acoes" }, el("button", { class: "botao principal", disabled: !p.gerado }, "Salvar")),
    suave("Os alertas aparecem no painel e no Histórico. O vigia só trabalha com o painel aberto.")),
    pastas.length > 0 && bloco("Espaço por pasta", disco.caixa));
}

// ---- Site

export async function telaSite(alvo, p) {
  if (!p.gerado) return alvo.replaceChildren(bloco("Compile primeiro", el("p", {}, "As regras do site ficam na pasta gerada pela compilação.")));
  const s = await ler(p, "site");
  if (!alvo.isConnected) return;
  const denovo = () => telaSite(alvo, p).catch((e) => avisar(e.message, true));
  alvo.replaceChildren(
    el("form", { class: "bloco", onsubmit: async (e) => {
      e.preventDefault();
      const f = new FormData(e.target);
      if (await executar(p, "site", { operacao: "paginas", manutencao: { ligada: f.has("ligada"), texto: f.get("aviso") }, erro: { titulo: f.get("titulo"), texto: f.get("texto") } }, "Páginas salvas. Já estão valendo.")) denovo();
    } },
    el("h2", {}, "Manutenção"),
    marca("ligada", "Mostrar um aviso no lugar de todas as páginas", s.manutencao.ligada),
    rotulo("Aviso", el("textarea", { name: "aviso", rows: 2, maxlength: 1000, placeholder: "Voltamos em alguns minutos.", value: s.manutencao.texto })),
    suave("As APIs e os webhooks também param e respondem com o código 503."),
    el("h2", {}, "Página não encontrada"),
    rotulo("Título", el("input", { name: "titulo", maxlength: 100, placeholder: "Página não encontrada", value: s.erro.titulo })),
    rotulo("Texto", el("textarea", { name: "texto", rows: 2, maxlength: 1000, placeholder: "Confira o endereço ou volte para o início.", value: s.erro.texto })),
    el("div", { class: "acoes" }, el("button", { class: "botao principal" }, "Salvar páginas"))),
    el("section", { class: "bloco" },
      el("div", { class: "cabeca" }, el("div", {}, el("h2", {}, "Redirecionamentos"), suave("Leva quem abre um endereço antigo para o novo.")),
        botao("Novo redirecionamento", () => janela("Novo redirecionamento", [
          rotulo("Endereço antigo", el("input", { name: "de", required: true, placeholder: "/antigo" })),
          rotulo("Endereço novo", el("input", { name: "para", required: true, placeholder: "/novo ou https://…" })),
          rotulo("Por quanto tempo", el("select", { name: "tempo" }, el("option", { value: "" }, "Por enquanto (302)"), el("option", { value: "1" }, "Para sempre (301)"))),
        ], "Criar", (f) => pedir("/api/acao", { projeto: p.pasta, acao: "site", operacao: "redirecionar", de: f.get("de"), para: f.get("para"), permanente: f.get("tempo") === "1" }))
          .then((certo) => { if (certo) { avisar("Redirecionamento criado."); denovo(); } }))),
      s.redirecionamentos.length ? tabela(["Antigo", "Novo", "Código", "Ação"], s.redirecionamentos.map((r) => [r.de, r.para, r.permanente ? "301" : "302",
        botao("Apagar", async () => { if (await confirmar(`Apagar ${r.de}?`, "Quem abrir o endereço antigo vai ver a página de erro.", "Apagar") && await executar(p, "site", { operacao: "tirar", de: r.de }, "Redirecionamento apagado.")) denovo(); }, "perigo pequeno")])) : suave("Nenhum ainda.")));
}

// ---- Histórico

const TIPOS = { acao: "Ação", alerta: "Alerta", resolvido: "Resolvido" };
export async function telaHistorico(alvo, p) {
  const { atividade } = await ler(p, "atividade");
  if (!alvo.isConnected) return;
  const lugar = el("div");
  const filtro = { texto: "", tipo: "" };
  const vistos = () => atividade.filter((a) => (!filtro.tipo || a.tipo === filtro.tipo) && a.texto.toLowerCase().includes(filtro.texto.toLowerCase()));
  const mostrar = () => {
    const lista = vistos();
    lugar.replaceChildren(lista.length ? tabela(["Quando", "Tipo", "O que aconteceu"], lista.map((a) => [diaHora(a.quando), el("span", { class: { alerta: "falha", resolvido: "certo" }[a.tipo] ?? "" }, TIPOS[a.tipo]), a.texto])) : suave(atividade.length ? "Nada encontrado." : "Nada aconteceu ainda."));
  };
  mostrar();
  alvo.replaceChildren(el("section", { class: "bloco" },
    el("div", { class: "barra-de-uso" },
      el("input", { type: "search", placeholder: "Procurar no histórico", "aria-label": "Procurar no histórico", oninput: (e) => { filtro.texto = e.target.value; mostrar(); } }),
      el("select", { "aria-label": "Tipo", onchange: (e) => { filtro.tipo = e.target.value; mostrar(); } }, el("option", { value: "" }, "Tudo"), Object.entries(TIPOS).map(([v, t]) => el("option", { value: v }, t))),
      botao("Baixar CSV", () => baixar("historico.csv", [["quando", "tipo", "texto"], ...vistos().map((a) => [new Date(a.quando).toISOString(), TIPOS[a.tipo], a.texto])]))),
    lugar, suave("Ficam as 500 ações mais novas. Valores de variáveis e do banco não são anotados.")));
}
