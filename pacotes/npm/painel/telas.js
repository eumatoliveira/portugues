// Telas do projeto: conselhos, funções, agenda, versões e variáveis.
import { avisar, bloco, botao, confirmar, el, executar, hora, janela, ler, numero, pedir, plural, tabela } from "./base.js";

const dataHora = (ms) => `${new Date(ms).toLocaleDateString("pt-BR")}, ${hora(ms, false)}`;
const suave = (texto) => el("p", { class: "suave" }, texto);
const rotulo = (texto, campo) => el("label", {}, texto, campo);

// ---- Conselhos

const NIVEIS = { erro: "Corrigir", atencao: "Atenção", dica: "Dica" };
export async function telaConselhos(alvo, p, rotaDaAba) {
  const { conselhos } = await ler(p, "conselhos");
  if (!alvo.isConnected) return;
  const denovo = () => telaConselhos(alvo, p, rotaDaAba).catch((e) => avisar(e.message, true));
  alvo.replaceChildren(el("section", { class: "bloco" },
    el("div", { class: "cabeca" }, el("h2", {}, conselhos.length ? plural(conselhos.length, "conselho", "conselhos") : "Tudo certo"), botao("Conferir de novo", denovo, "pequeno")),
    conselhos.length ? el("ul", { class: "conselhos" }, conselhos.map((c) => el("li", {},
      el("span", { class: `nivel nivel-${c.nivel}` }, NIVEIS[c.nivel]),
      el("div", {}, el("strong", {}, c.titulo), suave(c.texto)),
      el("div", { class: "acoes" },
        c.conserto && botao(c.conserto.operacao === "copiar" ? "Fazer cópia" : "Criar índice", async () => { if (await executar(p, "banco", c.conserto, "Pronto.")) denovo(); }, "principal pequeno"),
        c.aba && !c.conserto && el("a", { class: "botao pequeno", href: rotaDaAba(c.aba) }, "Abrir")))))
      : suave("O painel conferiu o código, o banco, os pedidos, a agenda e o disco.")));
}

// ---- Funções

/** Um número escrito como número vira número; verdadeiro e falso viram lógicos. */
const valor = (t) => (/^-?(0|[1-9]\d{0,14})([.,]\d+)?$/.test(t) ? Number(t.replace(",", ".")) : t === "verdadeiro" ? true : t === "falso" ? false : t);
const camposDe = (f, dados = {}) => (f.parametros.length
  ? el("div", { class: "campos" }, f.parametros.map((x) => rotulo(x, el("input", { name: `p-${x}`, value: dados[x] ?? "" }))))
  : suave("Esta função não recebe valores."));
const lerCampos = (form) => Object.fromEntries([...form].filter(([k]) => k.startsWith("p-")).map(([k, v]) => [k.slice(2), valor(v)]));
const nomeDa = (f) => f.rota.split("/").at(-1);
const GRUPOS = { api: "API", webhooks: "Webhook" };
const DICA = "Escreva números normalmente. Para sim ou não, use verdadeiro ou falso.";

export async function telaFuncoes(alvo, p, ligar) {
  const [{ funcoes }, { linhas }] = await Promise.all([ler(p, "funcoes"), ler(p, "registros")]);
  if (!alvo.isConnected) return;
  if (!funcoes) return alvo.replaceChildren(bloco("O projeto está desligado", el("p", {}, "Ligue para ver e testar as funções."), el("div", { class: "acoes" }, botao("Compilar e ligar", ligar, "principal"))));
  if (!funcoes.length) return alvo.replaceChildren(bloco("Nenhuma função para chamar", el("p", {}, "Crie um arquivo que termine em .api.ptg ou .webhook.ptg na tela Código.")));
  const numerosDe = (f) => {
    const caminho = `/${f.grupo}/${f.rota}`;
    const pedidos = linhas.filter((r) => { try { return r.tipo === "pedido" && decodeURIComponent(r.caminho).normalize("NFC") === caminho; } catch { return false; } });
    const tempos = pedidos.map((r) => r.ms).sort((a, b) => a - b);
    return [numero(pedidos.length), numero(pedidos.filter((r) => r.codigo >= 400).length), tempos.length ? `${numero(tempos[Math.ceil(tempos.length * 0.75) - 1])} ms` : "—"];
  };
  const testar = (f) => {
    const saida = el("div", { class: "pilha", role: "status" });
    return janela(`Testar ${nomeDa(f)}`, [camposDe(f), f.parametros.length > 0 && suave(DICA), saida], "Chamar", async (form) => {
      saida.replaceChildren("Chamando…");
      try {
        const r = await pedir("/api/chamar", { projeto: p.pasta, grupo: f.grupo, rota: f.rota, dados: lerCampos(form) });
        let texto = r.resposta;
        try { texto = JSON.stringify(JSON.parse(texto), null, 2); } catch { /* a resposta não é JSON */ }
        saida.replaceChildren(el("p", { class: r.codigo >= 400 ? "falha" : "certo" }, `${r.codigo >= 400 ? "Deu erro" : "Deu certo"}: código ${r.codigo}, ${numero(r.ms)} ms`), el("pre", { class: "resposta" }, texto));
      } catch (e) { saida.replaceChildren(); throw e; }
      return false;
    }).then(() => telaFuncoes(alvo, p, ligar).catch(() => {}));
  };
  alvo.replaceChildren(el("section", { class: "bloco" },
    tabela(["Função", "Tipo", "Recebe", "Pedidos", "Com erro", "Tempo comum", "Ação"], funcoes.map((f) => [
      el("strong", {}, nomeDa(f)), GRUPOS[f.grupo], f.parametros.join(", ") || "nada", ...numerosDe(f), botao("Testar", () => testar(f), "pequeno")])),
    suave("Contagem dos últimos 1.000 registros. Tempo comum: 3 em cada 4 pedidos terminam antes dele. Testar roda a função de verdade e pode mudar o banco.")),
  bloco("Endereços", el("ul", { class: "enderecos" }, funcoes.map((f) => el("li", {}, el("code", {}, `POST ${p.url}/${f.grupo}/${f.rota}`))))));
}

// ---- Agenda

const DIAS = ["domingo", "segunda", "terça", "quarta", "quinta", "sexta", "sábado"];
const dizerQuando = (q) => ({
  minutos: () => (q.cada === 1 ? "A cada minuto" : q.cada % 60 ? `A cada ${q.cada} minutos` : q.cada === 60 ? "A cada hora" : `A cada ${q.cada / 60} horas`),
  dia: () => `Todo dia às ${q.hora}`, semana: () => `${DIAS[q.semana].replace(/^./, (l) => l.toUpperCase())} às ${q.hora}`, uma: () => `Uma vez, ${dataHora(Date.parse(q.em))}`,
})[q.tipo]();

function novaTarefa(p, funcoes, depois) {
  const detalhe = el("div", { class: "campos" });
  const valores = el("div", { class: "pilha" });
  const mostrarQuando = (tipo) => detalhe.replaceChildren(...{
    minutos: () => [rotulo("De quanto em quanto tempo", el("select", { name: "cada", value: "60" }, [[1, "1 minuto"], [5, "5 minutos"], [15, "15 minutos"], [30, "30 minutos"], [60, "1 hora"], [360, "6 horas"], [720, "12 horas"]].map(([v, t]) => el("option", { value: v }, t))))],
    dia: () => [rotulo("Hora", el("input", { name: "hora", type: "time", required: true, value: "08:00" }))],
    semana: () => [rotulo("Dia", el("select", { name: "semana", value: "1" }, DIAS.map((d, i) => el("option", { value: i }, d)))), rotulo("Hora", el("input", { name: "hora", type: "time", required: true, value: "08:00" }))],
    uma: () => [rotulo("Data e hora", el("input", { name: "em", type: "datetime-local", required: true }))],
  }[tipo]());
  const mostrarValores = (i) => valores.replaceChildren(camposDe(funcoes[i]));
  mostrarQuando("dia");
  mostrarValores(0);
  return janela("Nova tarefa", [
    rotulo("Nome da tarefa", el("input", { name: "nome", required: true, maxlength: 80 })),
    rotulo("Função", el("select", { name: "funcao", onchange: (e) => mostrarValores(e.target.value) }, funcoes.map((f, i) => el("option", { value: i }, `${nomeDa(f)} (${GRUPOS[f.grupo]})`)))), valores,
    rotulo("Quando", el("select", { name: "tipo", value: "dia", onchange: (e) => mostrarQuando(e.target.value) }, [["dia", "Todo dia"], ["semana", "Uma vez por semana"], ["minutos", "De tempos em tempos"], ["uma", "Só uma vez"]].map(([v, t]) => el("option", { value: v }, t)))), detalhe,
  ], "Criar tarefa", (f) => {
    const { grupo, rota } = funcoes[f.get("funcao")];
    const tipo = f.get("tipo");
    const quando = { tipo, hora: f.get("hora"), em: tipo === "uma" ? new Date(f.get("em")).toISOString() : undefined, cada: Number(f.get("cada")), semana: Number(f.get("semana")) };
    return pedir("/api/acao", { projeto: p.pasta, acao: "agenda", operacao: "criar", tarefa: { nome: f.get("nome"), grupo, rota, dados: lerCampos(f), quando } });
  }).then((certo) => { if (certo) { avisar("Tarefa criada."); depois(); } });
}

export async function telaAgenda(alvo, p) {
  const [{ tarefas }, { funcoes }] = await Promise.all([ler(p, "agenda"), ler(p, "funcoes")]);
  if (!alvo.isConnected) return;
  const denovo = () => telaAgenda(alvo, p).catch((e) => avisar(e.message, true));
  const mudar = async (operacao, t, certo) => { if (await executar(p, "agenda", { operacao, id: t.id }, certo)) denovo(); };
  const vezes = tarefas.flatMap((t) => t.vezes.map((v) => ({ ...v, nome: t.nome }))).sort((a, b) => b.quando - a.quando).slice(0, 20);
  alvo.replaceChildren(
    el("section", { class: "bloco" },
      el("div", { class: "cabeca" }, el("p", { class: "suave" }, "Uma tarefa chama uma função na hora marcada. Só roda com o painel aberto e o projeto ligado."),
        botao("Nova tarefa", () => novaTarefa(p, funcoes, denovo), "principal", !funcoes?.length)),
      !funcoes?.length && suave(funcoes ? "Crie primeiro uma função em um arquivo .api.ptg." : "Ligue o projeto para criar uma tarefa."),
      tarefas.length ? tabela(["Tarefa", "Função", "Quando", "Próxima vez", "Ações"], tarefas.map((t) => [t.nome, nomeDa(t), dizerQuando(t.quando), t.ativa && t.proxima ? dataHora(t.proxima) : "Pausada", el("div", { class: "acoes" },
        botao("Rodar agora", async (e) => {
          e.target.disabled = true;
          try { const v = await pedir("/api/tarefa", { projeto: p.pasta, id: t.id }); avisar(v.certo ? `${t.nome} rodou.` : v.texto, !v.certo); } catch (erro) { avisar(erro.message, true); }
          denovo();
        }, "pequeno"),
        t.ativa ? botao("Pausar", () => mudar("pausar", t, "Tarefa pausada."), "pequeno") : botao("Continuar", () => mudar("ligar", t, "Tarefa ligada."), "pequeno"),
        botao("Apagar", async () => { if (await confirmar(`Apagar ${t.nome}?`, "A tarefa e o histórico dela somem.", "Apagar")) mudar("apagar", t, "Tarefa apagada."); }, "perigo pequeno"))])) : suave("Nenhuma tarefa ainda.")),
    ...(vezes.length ? [bloco("Últimas vezes", tabela(["Quando", "Tarefa", "Resultado", "Resposta"], vezes.map((v) => [`${new Date(v.quando).toLocaleDateString("pt-BR")}, ${hora(v.quando)}`, v.nome, el("span", { class: v.certo ? "certo" : "falha" }, v.certo ? "Deu certo" : "Falhou"), v.texto])))] : []));
}

// ---- Versões

export async function telaVersoes(alvo, p) {
  const { versoes } = await ler(p, "versoes");
  if (!alvo.isConnected) return;
  if (!versoes.length) return alvo.replaceChildren(bloco("Nenhuma versão ainda", el("p", {}, "O painel guarda uma versão do código cada vez que ele compila sem erros.")));
  alvo.replaceChildren(el("section", { class: "bloco" },
    suave("Cada versão é o código de uma compilação sem erros. Ficam as 50 mais novas. Voltar muda só o código: o banco e as variáveis ficam como estão."),
    tabela(["Quando", "O que mudou", "Ação"], versoes.map((v) => [dataHora(v.quando), v.mudou.join(", ") || "Nada",
      v.diferente.length ? botao("Voltar para esta", async () => {
        if (await confirmar(`Voltar para ${dataHora(v.quando)}?`, `Mudam: ${v.diferente.join(", ")}. O código de agora vira uma versão, para você poder desfazer.`, "Voltar para esta", "principal")
          && await executar(p, "versao", { versao: v.nome }, "O código voltou para a versão escolhida.")) telaVersoes(alvo, p).catch((e) => avisar(e.message, true));
      }, "pequeno") : "É o código de agora"]))));
}

// ---- Variáveis

export async function telaVariaveis(alvo, p) {
  if (!p.gerado) return alvo.replaceChildren(bloco("Compile primeiro", el("p", {}, "As variáveis ficam na pasta gerada pela compilação.")));
  const { variaveis } = await ler(p, "variaveis");
  if (!alvo.isConnected) return;
  const denovo = () => telaVariaveis(alvo, p).catch((e) => avisar(e.message, true));
  const guardar = (titulo, v) => janela(titulo, [
    !v && rotulo("Nome", el("input", { name: "nome", required: true, pattern: "[A-Za-z_][A-Za-z0-9_]*", title: "Letras sem acento, números e _", placeholder: "MINHA_VARIAVEL" })),
    rotulo(v?.secreta ? "Novo valor" : "Valor", el("input", { name: "valor", type: v?.secreta ? "password" : "text", autocomplete: "off", value: v?.valor ?? "" })),
    suave("Se o projeto estiver ligado, ele liga de novo para usar o valor."),
  ], "Salvar", (f) => pedir("/api/acao", { projeto: p.pasta, acao: "variavel", operacao: "salvar", nome: v?.nome ?? f.get("nome"), valor: f.get("valor") }))
    .then((certo) => { if (certo) { avisar("Variável salva."); denovo(); } });
  alvo.replaceChildren(el("section", { class: "bloco" },
    el("div", { class: "cabeca" }, suave("Valores que ficam fora do código, no arquivo .env."), el("div", { class: "acoes" }, botao("Nova variável", () => guardar("Nova variável"), "principal"),
      botao("Colar várias", () => janela("Colar várias variáveis", [rotulo("Uma por linha, no formato NOME=valor", el("textarea", { name: "texto", rows: 8, required: true, spellcheck: "false" })), suave("Um nome que já existe recebe o valor novo.")], "Salvar todas", (f) => pedir("/api/acao", { projeto: p.pasta, acao: "variavel", operacao: "importar", texto: f.get("texto") }))
        .then((certo) => { if (certo) { avisar("Variáveis salvas."); denovo(); } })))),
    variaveis.length ? tabela(["Nome", "Valor", "Ações"], variaveis.map((v) => [el("code", {}, v.nome), v.vazia ? "Vazio" : v.secreta ? "Escondido" : v.valor, el("div", { class: "acoes" },
      botao("Mudar", () => guardar(`Mudar ${v.nome}`, v), "pequeno"),
      botao("Apagar", async () => { if (await confirmar(`Apagar ${v.nome}?`, "O projeto deixa de receber este valor.", "Apagar") && await executar(p, "variavel", { operacao: "apagar", nome: v.nome }, "Variável apagada.")) denovo(); }, "perigo pequeno"))])) : suave("Nenhuma variável ainda."),
    suave("Nomes com SENHA, SEGREDO, TOKEN ou CHAVE ficam escondidos: dá para trocar, mas não para ver aqui.")));
}
