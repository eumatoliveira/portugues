// Tela Código: ver, colorir e mudar os arquivos .ptg do projeto.
import { avisar, botao, confirmar, el, executar, janela, ler, pedir, plural, tamanho } from "./base.js";

/** Palavras de cada idioma. Um teste Rust confere esta lista com o compilador. */
const PALAVRAS = {
  pt: {
    palavra: ["variável", "constante", "função", "retorne", "se", "senão", "enquanto", "para", "em", "até", "pare", "continue", "repita", "vezes", "e", "ou", "não", "idioma", "português"],
    logico: ["verdadeiro", "falso"],
    pronta: ["escreva", "leia", "número", "texto", "tamanho", "adicione", "título", "botão", "limpe", "guarde", "busque", "abra", "treine", "preveja", "acerto", "agrupe", "pergunte", "encontre", "trate", "complete", "filtre", "escolha", "inclua", "ordene", "junte", "resuma", "calcule", "compare", "mostre", "exporte", "rode"],
  },
  en: {
    palavra: ["variable", "constant", "function", "return", "if", "else", "while", "for", "in", "to", "break", "continue", "repeat", "times", "and", "or", "not", "language", "english"],
    logico: ["true", "false"],
    pronta: ["print", "read", "number", "text", "length", "add", "title", "button", "clear", "save", "load", "open", "train", "predict", "accuracy", "group", "ask", "find", "clean", "fill", "filter", "choose", "include", "sort", "join", "summarize", "calculate", "compare", "show", "export", "run"],
  },
  es: {
    palavra: ["variable", "constante", "función", "retorna", "si", "sino", "mientras", "para", "en", "hasta", "rompe", "continúa", "repite", "veces", "y", "o", "no", "idioma", "español"],
    logico: ["verdadero", "falso"],
    pronta: ["escribe", "lee", "número", "texto", "longitud", "agrega", "título", "botón", "limpia", "guarda", "busca", "abre", "entrena", "predice", "acierto", "agrupa", "pregunta", "encuentra", "trata", "completa", "filtra", "elige", "incluye", "ordena", "une", "resume", "calcula", "compara", "muestra", "exporta", "ejecuta"],
  },
};
const semAcento = (t) => t.normalize("NFD").replace(/[\u0300-\u036f]/g, "");
const TIPO = Object.fromEntries(Object.entries(PALAVRAS).map(([id, grupos]) => [id, new Map(Object.entries(grupos).flatMap(([tipo, lista]) => lista.map((p) => [semAcento(p), tipo])))]));
const idiomaDe = (texto) => (/^\s*language\s+english\b/.test(texto) ? "en" : /^\s*idioma\s+espa[nñ]ol\b/.test(texto) ? "es" : "pt");
const PEDACOS = /(\/\/.*|\/\*[\s\S]*?(?:\*\/|$))|("(?:\\.|[^"\\\n])*"?)|(\d+(?:\.\d+)?)|([\p{L}_][\p{L}\p{N}\p{M}_]*)|([-+*/%=<>!()[\]]+)/gu;

/** Uma função pode vir sem parênteses: `escreva "Olá"`, `x = dobro 4`. Um nome que recebe valor não é função. */
function tipoDaPalavra(texto, inicio, fim, idioma) {
  const tipo = TIPO[idioma].get(semAcento(texto.slice(inicio, fim)));
  const antes = texto.slice(texto.lastIndexOf("\n", inicio - 1) + 1, inicio);
  const depois = texto.slice(fim).split("\n", 1)[0].replace(/\/\/.*/, "");
  const seguinte = depois.match(/^\s+([\p{L}_][\p{L}\p{N}\p{M}_]*)/u)?.[1];
  const repete = TIPO[idioma].get(semAcento(antes.trim().split(/\s+/)[0] ?? ""));
  if (tipo === "palavra" && /^(repita|repeat|repite)$/.test(texto.slice(inicio, fim)) && (antes.trim() || /^\s*(=|$)/.test(depois))) return null;
  if (tipo === "palavra" && /^(vezes|times|veces)$/.test(texto.slice(inicio, fim)) && !(repete && /^\s*(repita|repeat|repite)\s+\S/.test(antes) && !depois.trim())) return null;
  if (tipo && tipo !== "pronta") return tipo;
  if (/^\s*=(?!=)/.test(depois) && !antes.trim()) return null;
  const valor = /^\s*\(|^\s+(["\d[]|-\S)/.test(depois) || (seguinte && !["palavra"].includes(TIPO[idioma].get(semAcento(seguinte))));
  const comeco = !antes.trim() || /(^|[^=!<>])=\s*$/.test(antes) || /(^|\s)(retorne|return|retorna|em|in|en)\s+$/.test(antes);
  if (tipo) return valor || (comeco && !depois.trim()) ? tipo : null;
  if (/(^|\s)(função|funcao|function|función|funcion)\s+$/.test(antes)) return "funcao";
  return /^\s*\(/.test(depois) || (comeco && valor) || (!antes.trim() && !depois.trim()) ? "funcao" : null;
}

/** Devolve os pedaços coloridos do código. As cores são as mesmas da extensão do VS Code. */
function colorir(texto, idioma = idiomaDe(texto)) {
  const partes = [];
  let fim = 0;
  const por = (tipo, t) => partes.push(tipo ? el("span", { class: `c-${tipo}` }, t) : t);
  for (const m of texto.matchAll(PEDACOS)) {
    if (m.index > fim) por(null, texto.slice(fim, m.index));
    fim = m.index + m[0].length;
    if (m[1]) por("comentario", m[0]);
    else if (m[2]) {
      // Dentro do texto, {nome} é código.
      for (const t of m[0].split(/((?<!\\)\{[^{}"]*\})/)) {
        if (t.startsWith("{") && t.endsWith("}")) partes.push(el("span", { class: "c-palavra" }, "{"), ...colorir(t.slice(1, -1), idioma), el("span", { class: "c-palavra" }, "}"));
        else if (t) por("texto", t);
      }
    } else if (m[3]) por("logico", m[0]);
    else if (m[4]) por(tipoDaPalavra(texto, m.index, fim, idioma), m[0]);
    else por("sinal", m[0]);
  }
  por(null, texto.slice(fim));
  return partes;
}

/** Campo de texto com cores: o texto colorido fica atrás e o cursor na frente. */
function editor(nome, texto, mudou, salvar) {
  const fundo = el("pre", { "aria-hidden": "true" });
  const numeros = el("div", { class: "numeros", "aria-hidden": "true" });
  const pintar = () => {
    // Uma linha vazia no fim precisa de algo para ter altura.
    fundo.replaceChildren(...(nome.endsWith(".ptg") ? colorir(campo.value) : [campo.value]), "\n");
    numeros.textContent = campo.value.split("\n").map((_, i) => i + 1).join("\n");
    campo.rows = Math.max(12, campo.value.split("\n").length + 1);
  };
  let sair = false;
  const campo = el("textarea", {
    value: texto, spellcheck: "false", autocapitalize: "off", autocomplete: "off", wrap: "off", "aria-label": `Código de ${nome}`, "aria-describedby": "ajuda-do-editor",
    oninput: () => { pintar(); mudou(campo.value); },
    onscroll: () => { fundo.scrollLeft = campo.scrollLeft; },
    onkeydown: (e) => {
      const por = (t) => { e.preventDefault(); document.execCommand("insertText", false, t); };
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") { e.preventDefault(); salvar(); }
      else if (e.key === "Tab" && !e.shiftKey && !sair) por("    ");
      else if (e.key === "Enter" && !e.ctrlKey && !e.isComposing) por(`\n${campo.value.slice(0, campo.selectionStart).split("\n").at(-1).match(/^\s*/)[0]}`);
      // Esc e depois Tab sai do campo, para quem usa só o teclado.
      sair = e.key === "Escape" || (sair && e.key === "Shift");
    },
  });
  pintar();
  return {
    caixa: el("div", { class: "editor" }, numeros, el("div", { class: "folha" }, fundo, campo)), campo,
    irPara(linha) {
      const inicio = campo.value.split("\n").slice(0, linha).join("\n").length + (linha ? 1 : 0);
      campo.focus();
      campo.setSelectionRange(inicio, inicio);
    },
  };
}

/** Mudanças ainda não salvas: "pasta|arquivo" → { texto, marca }. Trocar de tela não perde nada. */
const rascunhos = new Map();
addEventListener("beforeunload", (e) => { if (rascunhos.size) e.preventDefault(); });

const FINAIS = { ".ptg": "Programa: roda no terminal", ".web.ptg": "Página: abre no navegador", ".api.ptg": "API: outros programas chamam", ".webhook.ptg": "Webhook: recebe avisos de outros sites", ".mcp.ptg": "MCP: um assistente de IA usa" };
const COMECOS = {
  ".ptg": 'escreva "Olá, mundo!"\n', ".web.ptg": 'título "Minha página"\nescreva "Olá!"\n', ".api.ptg": "// Soma dois números.\nfunção somar a b\n    retorne a + b\n",
  ".webhook.ptg": '// Recebe um aviso.\nfunção receber mensagem\n    escreva "Chegou: {mensagem}"\n    retorne "certo"\n', ".mcp.ptg": '// Diz olá para uma pessoa.\nfunção dizer_olá nome\n    retorne "Olá, {nome}!"\n',
};

export async function telaCodigo(alvo, p, pedido, rotaDoArquivo) {
  const { arquivos } = await ler(p, "arquivos");
  if (!alvo.isConnected) return;
  const abrir = (nome) => { const nova = rotaDoArquivo(nome); if (location.hash === nova) telaCodigo(alvo, p, nome, rotaDoArquivo); else location.hash = nova; };
  const atual = arquivos.find((a) => a.nome === pedido) ?? arquivos[0];
  const chave = (nome) => `${p.pasta}|${nome}`;

  const novo = () => janela("Novo arquivo", el("div", { class: "campos" },
    el("label", {}, "Nome, sem espaços", el("input", { name: "nome", required: true, maxlength: 60, pattern: "[\\p{L}\\p{N}_\\-]+", title: "Letras, números, _ ou -" })),
    el("label", {}, "O que ele é", el("select", { name: "fim" }, Object.entries(FINAIS).map(([v, t]) => el("option", { value: v }, t))))), "Criar arquivo",
  async (f) => {
    const nome = f.get("nome").trim() + f.get("fim");
    await pedir("/api/acao", { projeto: p.pasta, acao: "arquivo", operacao: "criar", nome, texto: `idioma português\n\n${COMECOS[f.get("fim")]}` });
    abrir(nome);
  });

  const lista = el("section", { class: "bloco lista" }, el("h2", {}, "Arquivos"),
    el("ul", {}, arquivos.map((a) => el("li", {}, el("button", { type: "button", "aria-current": a === atual && "true", onclick: () => abrir(a.nome) },
      el("span", {}, a.nome), el("span", { class: "suave" }, rascunhos.has(chave(a.nome)) ? "não salvo" : tamanho(a.tamanho)))))),
    botao("Novo arquivo", novo));
  const conteudo = el("section", { class: "bloco" }, atual ? "Lendo…" : "Este projeto ainda não tem arquivos.");
  alvo.replaceChildren(el("div", { class: "duas" }, lista, conteudo));
  if (!atual) return;

  const lido = await ler(p, "arquivo", { nome: atual.nome });
  if (!conteudo.isConnected) return;
  const id = chave(atual.nome);
  let { marca } = rascunhos.get(id) ?? lido;
  let salvo = lido.texto;
  const situacao = el("span", { class: "suave", role: "status" });
  const problemas = el("div", { class: "pilha" });
  const mostrar = () => {
    const mudou = ed.campo.value !== salvo;
    situacao.textContent = mudou ? "Mudanças não salvas" : "Tudo salvo";
    desfazer.disabled = !mudou;
    lista.querySelector('[aria-current] .suave').textContent = mudou ? "não salvo" : tamanho(new Blob([salvo]).size);
  };
  const salvar = async () => {
    const texto = ed.campo.value;
    gravar.disabled = true;
    try {
      const { erros } = await pedir("/api/acao", { projeto: p.pasta, acao: "arquivo", operacao: "salvar", nome: atual.nome, texto, marca });
      ({ marca } = await ler(p, "arquivo", { nome: atual.nome }));
      salvo = texto;
      if (ed.campo.value === texto) rascunhos.delete(id); else rascunhos.set(id, { texto: ed.campo.value, marca });
      mostrarErros(erros);
      const graves = erros.filter((e) => e.severity === 1).length;
      avisar(graves ? `Salvo, mas o código tem ${plural(graves, "erro", "erros")}.` : "Salvo e compilado.", graves > 0);
      mostrar();
    } catch (e) { avisar(e.message, true); } finally { gravar.disabled = false; }
  };
  const mostrarErros = (erros) => problemas.replaceChildren(...(erros.length ? [el("h3", {}, "O que corrigir"), el("ul", { class: "erros" }, erros.map((e) => {
    const nome = e.file.replaceAll("\\", "/");
    const daqui = nome === atual.nome || nome.endsWith(`/${atual.nome}`);
    const texto = `${daqui ? "Linha" : `${nome}, linha`} ${e.range.start.line + 1}: ${e.message.replace(" | ", " ")}`;
    return el("li", {}, daqui ? el("button", { type: "button", class: "ligacao", onclick: () => ed.irPara(e.range.start.line) }, texto) : texto);
  }))] : []));
  const ed = editor(atual.nome, rascunhos.get(id)?.texto ?? lido.texto, (texto) => {
    if (texto === salvo) rascunhos.delete(id); else rascunhos.set(id, { texto, marca });
    mostrar();
  }, salvar);
  const gravar = botao("Salvar", salvar, "principal");
  const desfazer = botao("Desfazer mudanças", async () => {
    if (!(await confirmar("Desfazer as mudanças?", "O texto volta para o que está salvo no arquivo.", "Desfazer mudanças"))) return;
    rascunhos.delete(id);
    telaCodigo(alvo, p, atual.nome, rotaDoArquivo);
  });
  const fim = atual.nome.match(/(\.(web|api|webhook|mcp))?\.ptg$/)?.[0];
  conteudo.replaceChildren(
    el("div", { class: "cabeca" }, el("h2", {}, atual.nome), situacao), ed.caixa,
    el("div", { class: "acoes" }, gravar, desfazer,
      ...(fim ? [
        botao("Renomear", () => janela(`Renomear ${atual.nome}`, el("label", {}, `Novo nome, terminando em ${fim}`, el("input", { name: "novo", required: true, value: atual.nome.split("/").at(-1) })), "Salvar nome", async (f) => {
          await pedir("/api/acao", { projeto: p.pasta, acao: "arquivo", operacao: "renomear", nome: atual.nome, novo: f.get("novo") });
          const novoNome = [...atual.nome.split("/").slice(0, -1), f.get("novo").trim()].join("/");
          if (rascunhos.has(id)) { rascunhos.set(chave(novoNome), rascunhos.get(id)); rascunhos.delete(id); }
          abrir(novoNome);
        })),
        botao("Apagar", async () => {
          if (await confirmar(`Apagar ${atual.nome}?`, "O arquivo vai para a Lixeira.", "Apagar") && await executar(p, "arquivo", { operacao: "apagar", nome: atual.nome }, "O arquivo foi para a Lixeira.")) { rascunhos.delete(id); abrir(""); }
        }, "perigo")] : [])),
    problemas,
    el("p", { class: "suave", id: "ajuda-do-editor" }, "Ctrl + S salva e compila. Tab avança 4 espaços. Para sair do campo pelo teclado, aperte Esc e depois Tab."));
  mostrarErros(p.erros);
  mostrar();
}
