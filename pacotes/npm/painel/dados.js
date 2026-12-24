// Tela Dados e treino: buscar, tratar, treinar e guardar como programa .ptg.
import { avisar, bloco, botao, confirmar, el, janela, lembrar, ler, numero, pedir, plural, tabela, tamanho } from "./base.js";
import { barras, quadro } from "./graficos.js";

const suave = (...texto) => el("p", { class: "suave" }, ...texto);
const opcoes = (lista) => lista.map((c) => el("option", { value: c }, c));
const PRONTOS = [
  ["Flores Iris", "Medidas de 150 flores. Bom para o primeiro treino.", "huggingface:scikit-learn/iris", "iris"],
  ["População do Brasil", "Um valor por ano, do Banco Mundial.", "https://api.worldbank.org/v2/country/BR/indicator/SP.POP.TOTL?format=json&per_page=100", "populacao-brasil"],
  ["Estados do Brasil", "Nome, sigla e região, do IBGE.", "https://servicodados.ibge.gov.br/api/v1/localidades/estados", "estados"],
];
const celula = (v) => (v === "" || v === null ? el("span", { class: "suave" }, "vazio") : typeof v === "number" ? v.toLocaleString("pt-BR", { maximumFractionDigits: 4 }) : typeof v === "boolean" ? (v ? "verdadeiro" : "falso") : String(v).slice(0, 80));
const eNumero = (v) => /^-?(\d+(\.\d+)?|\.\d+)$/.test(v);

export async function telaDados(alvo, p) {
  if (!p.gerado) return alvo.replaceChildren(bloco("Compile primeiro", el("p", {}, "Esta tela usa o motor que a compilação gera. Aperte Compilar.")));
  const chave = `dados-${p.pasta}`;
  const { tabelas } = await ler(p, "tabelas-csv");
  if (!alvo.isConnected) return;
  const salvo = lembrar.ler(chave, {});
  let nome = tabelas.some((t) => t.nome === salvo.nome) ? salvo.nome : tabelas[0]?.nome;
  let passos = nome === salvo.nome && Array.isArray(salvo.passos) ? salvo.passos : [];
  let visto = null, treino = null, vez = 0;
  const guardar = () => lembrar.guardar(chave, { nome, passos });

  const corpo = el("div", { class: "pilha" });
  const situacao = el("p", { role: "status", class: "suave" });
  const denovo = (qual) => { nome = qual; passos = []; guardar(); return telaDados(alvo, p).catch((e) => avisar(e.message, true)); };

  /** Pede a conta e mostra. `mais` pode ter `colunas` e `linha`. Uma janela mostra o erro nela mesma. */
  async function calcular(novos = passos, mais = {}, naJanela = false) {
    const minha = ++vez;
    situacao.textContent = mais.colunas ? "Treinando…" : "Calculando…";
    try {
      const r = await pedir("/api/dados", { projeto: p.pasta, nome, passos: novos, ...mais });
      if (minha !== vez) return false;
      passos = novos; visto = r; guardar();
      return true;
    } catch (e) {
      if (naJanela) throw e;
      if (minha === vez) avisar(e.message, true);
      return false;
    } finally {
      if (minha === vez) situacao.textContent = "";
    }
  }
  const mudarPassos = async (novos) => { if (await calcular(novos)) { treino = null; desenhar(); } };
  const juntar = (passo) => mudarPassos([...passos, passo]);

  // ---- 1. Escolher os dados

  const trazer = async (corpoDoPedido) => {
    avisar("Trazendo os dados…");
    const r = await pedir("/api/acao", { projeto: p.pasta, acao: "dados", operacao: "importar", ...corpoDoPedido });
    avisar(`${r.nome} está no projeto, com ${plural(r.linhas, "linha", "linhas")}.`);
    await denovo(r.nome);
  };
  const baixar = async (titulo, origem, comoNome, detalhes) => {
    const site = origem.startsWith("huggingface:") ? "huggingface.co" : new URL(origem).host;
    if (await confirmar(`Baixar ${titulo}?`, `O painel vai pedir a tabela para ${site} e salvar uma cópia em CSV neste projeto. ${detalhes}`, "Baixar", "principal")) await trazer({ origem, nome: comoNome }).catch((e) => avisar(e.message, true));
  };
  const achados = el("div", { class: "pilha" });
  const arquivo = el("input", { type: "file", accept: ".csv,.json", "aria-label": "Arquivo CSV ou JSON", onchange: async () => {
    const [f] = arquivo.files;
    if (!f) return;
    if (f.size > 20e6) return avisar("O arquivo pode ter até 20 MB.", true);
    const bytes = await f.arrayBuffer();
    let texto;
    try { texto = new TextDecoder("utf-8", { fatal: true }).decode(bytes); } catch { texto = new TextDecoder("windows-1252").decode(bytes); }
    trazer({ nome: f.name, texto }).catch((e) => avisar(e.message, true));
  } });
  const escolher = bloco("1. Escolha os dados",
    tabelas.length > 0 && el("label", {}, "Tabela deste projeto", el("select", { value: nome, onchange: (e) => denovo(e.target.value) }, tabelas.map((t) => el("option", { value: t.nome }, `${t.nome} · ${tamanho(t.tamanho)}`)))),
    el("label", {}, tabelas.length ? "Ou envie um arquivo do computador (CSV ou JSON)" : "Envie um arquivo do computador (CSV ou JSON)", arquivo),
    el("details", { open: !tabelas.length }, el("summary", {}, "Buscar dados na internet"),
      el("div", { class: "pilha" },
        el("form", { class: "barra-de-uso", onsubmit: async (e) => {
          e.preventDefault();
          achados.replaceChildren("Procurando…");
          try {
            const { conjuntos } = await pedir(`/api/conjuntos?${new URLSearchParams({ busca: new FormData(e.target).get("busca") })}`);
            achados.replaceChildren(conjuntos.length ? tabela(["Conjunto", "Licença", "Linhas", "Baixado", ""], conjuntos.map((d) => [
              el("div", {}, el("a", { href: `https://huggingface.co/datasets/${d.id}`, target: "_blank", rel: "noopener" }, d.nome), suave(d.sobre)),
              d.licenca || "Não informada", d.linhas || "?", numero(d.baixados),
              d.cadastro ? "Pede cadastro no site" : botao("Baixar", () => baixar(d.nome, `huggingface:${d.id}`, d.id.split("/").at(-1), `São no máximo 1.000 linhas. Licença: ${d.licenca || "não informada. Confira no site antes de usar"}.`), "pequeno")])) : suave("Nada encontrado. Tente uma palavra em inglês, como “house” ou “sales”."));
          } catch (erro) { achados.replaceChildren(el("p", { class: "falha" }, erro.message)); }
        } }, el("input", { type: "search", name: "busca", required: true, maxlength: 100, placeholder: "Exemplo: house prices", "aria-label": "Buscar conjuntos de dados" }), el("button", { class: "botao" }, "Buscar")),
        suave("A busca envia só essas palavras para o Hugging Face. Lá, a maioria dos conjuntos está em inglês."),
        achados,
        el("h3", {}, "Para começar"),
        el("div", { class: "ferramentas" }, PRONTOS.map(([titulo, sobre, origem, comoNome]) => el("button", { type: "button", class: "ferramenta", onclick: () => baixar(titulo, origem, comoNome, sobre) }, el("span", {}, el("strong", {}, titulo), el("span", { class: "suave" }, sobre))))),
        el("form", { class: "barra-de-uso", onsubmit: (e) => { e.preventDefault(); const endereco = new FormData(e.target).get("endereco").trim(); try { baixar("esta tabela", endereco, new URL(endereco).pathname.split("/").at(-1) || "dados", "Baixe só de sites em que você confia."); } catch { avisar("Este endereço não é válido.", true); } } },
          el("input", { type: "url", name: "endereco", required: true, pattern: "https://.*", placeholder: "https://site.com/tabela.csv", "aria-label": "Endereço de uma tabela CSV ou JSON" }), el("button", { class: "botao" }, "Baixar endereço")))));

  // ---- 2. Tratar e organizar

  const perguntar = (titulo, campos, passo) => janela(titulo, el("div", { class: "campos" }, campos), "Aplicar", async (f) => { if (!(await calcular([...passos, passo(f)], {}, true))) return false; treino = null; desenhar(); });
  const filtrar = () => perguntar("Ficar só com algumas linhas", [
    el("label", {}, "Coluna", el("select", { name: "coluna" }, opcoes(visto.colunas))),
    el("label", {}, "Condição", el("select", { name: "sinal" }, [["=", "é igual a"], ["!=", "é diferente de"], [">", "é maior que"], [">=", "é maior ou igual a"], ["<", "é menor que"], ["<=", "é menor ou igual a"]].map(([v, t]) => el("option", { value: v }, t)))),
    el("label", {}, "Valor", el("input", { name: "valor", autocomplete: "off" }))], (f) => ["filtre", `${f.get("coluna")} ${f.get("sinal")} ${f.get("valor").trim()}`.trim()]);
  const ordenar = () => perguntar("Ordenar as linhas", [
    el("label", {}, "Coluna", el("select", { name: "coluna" }, opcoes(visto.colunas))),
    el("label", {}, "Ordem", el("select", { name: "ordem" }, el("option", { value: "" }, "Do menor para o maior"), el("option", { value: "decrescente" }, "Do maior para o menor")))], (f) => ["ordene", f.get("coluna"), ...(f.get("ordem") ? ["decrescente"] : [])]);
  const caixinhas = (colunas, marcada = () => true) => colunas.map((c) => el("label", { class: "linha" }, el("input", { type: "checkbox", name: "colunas", value: c, checked: marcada(c) }), c));
  const colunas = () => perguntar("Quais colunas ficam?", caixinhas(visto.colunas), (f) => ["escolha", f.getAll("colunas")]);

  function tratar() {
    const vazios = visto.resumo.slice(1).reduce((s, l) => s + l[2], 0);
    const [titulos, ...resumo] = visto.resumo;
    const qual = el("select", { "aria-label": "Coluna do gráfico", onchange: () => mostrar() }, opcoes(visto.colunas));
    const grafico = quadro("Como os valores se dividem", "Quantas linhas há em cada valor ou faixa", barras(false), (itens) => [["Valor", "Linhas"], itens.map((i) => [i.nome, i.texto])]);
    const mostrar = () => grafico.mostrar(visto.contagens[visto.colunas.indexOf(qual.value)].map(([n, v]) => ({ nome: n, valor: v, texto: numero(v) })));
    mostrar();
    return [
      bloco("2. Trate e organize",
        suave("O arquivo original nunca muda. Cada botão vira um passo, e você pode tirar qualquer um."),
        el("div", { class: "acoes" }, botao("Limpar", () => juntar(["trate"]), "principal"), botao("Preencher vazios", () => juntar(["complete"]), "", !vazios), botao("Filtrar linhas", filtrar), botao("Ordenar", ordenar), botao("Escolher colunas", colunas)),
        el("details", {}, el("summary", {}, "O que cada botão faz"), el("ul", {},
          el("li", {}, "Limpar: tira espaços, linhas vazias e linhas repetidas. Marcas como “n/a” viram vazio. “R$ 1.234,50” vira número."),
          el("li", {}, "Preencher vazios: usa o valor do meio nos números e o mais comum nos textos."),
          el("li", {}, "Filtrar, Ordenar e Escolher colunas: abrem uma janela com as opções."))),
        passos.length > 0 && el("ol", { class: "passos", "aria-label": "Passos" }, passos.map(([f, ...resto], i) => el("li", {},
          el("code", {}, [f, ...resto.map((v) => (Array.isArray(v) ? v.join(", ") : v))].join(" ")), botao("Tirar", () => mudarPassos(passos.filter((_, k) => k !== i)), "pequeno")))),
        el("p", {}, `${plural(visto.total, "linha", "linhas")}, ${plural(visto.colunas.length, "coluna", "colunas")}, ${plural(vazios, "valor vazio", "valores vazios")}.${visto.total > visto.linhas.length ? ` Aqui estão as primeiras ${visto.linhas.length}.` : ""}`),
        tabela(visto.colunas, visto.linhas.map((l) => l.map(celula)))),
      bloco("Estatística de cada coluna", tabela(titulos, resumo.map((l) => l.map((v) => (v === "" ? "" : celula(v))))),
        el("details", {}, el("summary", {}, "O que querem dizer"), el("ul", {},
          el("li", {}, "Média: a soma dividida pela quantidade."), el("li", {}, "Mediana: o valor do meio. Metade fica abaixo dela."),
          el("li", {}, "Desvio: quanto os valores se espalham. Perto de 0, são quase iguais."), el("li", {}, "25% e 75%: um quarto dos valores fica abaixo do primeiro e um quarto acima do segundo.")))),
      el("div", { class: "pilha" }, el("label", {}, "Coluna do gráfico", qual), grafico.caixa),
    ];
  }

  // ---- 3. Treinar

  const linhaDe = (c) => visto.resumo.slice(1).find((l) => l[0] === c) ?? [];
  /** Um número de identificação não ajuda a prever: ele nunca se repete. */
  const pareceNumeroDeOrdem = (c) => visto.total > 10 && linhaDe(c)[3] === visto.total && /^(id|c[oó]digo|n[uú]mero|unnamed.*|index)$/i.test(c.trim());
  /** Uma coluna que tem sempre o mesmo valor não ensina nada. */
  const muda = (c) => linhaDe(c)[3] > 1;
  const numerica = (c) => typeof linhaDe(c)[4] === "number";
  function treinar() {
    if (visto.colunas.length < 2 || visto.total < 2) return bloco("3. Treine um modelo", suave("O treino precisa de pelo menos 2 colunas e 2 linhas."));
    const resposta = el("select", { name: "resposta", value: treino?.colunas.at(-1) ?? visto.colunas.findLast(muda) ?? visto.colunas.at(-1), onchange: () => pistas() }, opcoes(visto.colunas));
    const lugar = el("fieldset", {});
    const pistas = () => lugar.replaceChildren(el("legend", {}, "Quais colunas dão pistas?"), ...caixinhas(visto.colunas.filter((c) => c !== resposta.value), (c) => (treino ? treino.colunas.includes(c) : muda(c) && !pareceNumeroDeOrdem(c))));
    pistas();
    const resultado = el("div", { class: "pilha" });
    const m = treino && visto.modelo;
    if (m) {
      const entradas = treino.colunas.slice(0, -1);
      resultado.append(
        m.acerto === null ? el("p", {}, "O modelo aprendeu, mas há menos de 10 linhas. Não dá para medir o acerto.")
          : el("p", {}, el("strong", {}, `Acerto: ${numero(m.acerto)}%`), m.classes ? `. É a parte certa nas linhas guardadas para a prova, que ele não viu.` : ". Perto de 100 é bom. Perto de 0 é igual a chutar a média."),
        m.classes && m.classes === m.linhas ? el("p", { class: "falha" }, "Cada linha tem uma resposta diferente. O modelo não consegue aprender com isso.") : "",
        el("form", { class: "pilha", onsubmit: async (e) => {
          e.preventDefault();
          const f = new FormData(e.target);
          const linha = entradas.map((c, i) => { const v = f.get(`c${i}`).trim(); return numerica(c) && eNumero(v.replace(",", ".")) ? Number(v.replace(",", ".")) : v; });
          if (await calcular(passos, { colunas: treino.colunas, linha })) { treino.linha = linha; desenhar(true); }
        } }, el("h3", {}, "Teste uma previsão"), el("div", { class: "campos" }, entradas.map((c, i) => el("label", {}, c, el("input", { name: `c${i}`, autocomplete: "off", required: numerica(c), inputmode: numerica(c) ? "decimal" : "text", value: treino.linha?.[i] ?? visto.linhas[0]?.[visto.colunas.indexOf(c)] ?? "" })))),
        el("div", { class: "acoes" }, el("button", { class: "botao" }, "Prever")),
        m.previsao !== undefined && el("p", { role: "status" }, `${treino.colunas.at(-1)}: `, el("strong", {}, celula(m.previsao)))));
    }
    return bloco("3. Treine um modelo",
      el("label", {}, "O que você quer descobrir?", resposta), lugar,
      el("div", { class: "acoes" }, botao("Treinar", async () => {
        const marcadas = [...lugar.querySelectorAll("input:checked")].map((x) => x.value);
        if (!marcadas.length) return avisar("Marque pelo menos uma coluna de pista.", true);
        const colunas = [...marcadas, resposta.value];
        if (await calcular(passos, { colunas })) { treino = { colunas }; desenhar(true); }
      }, "principal")),
      suave("Uma em cada 5 linhas fica guardada para a prova. O treino roda neste computador. Ele não treina modelos de linguagem."),
      resultado);
  }

  // ---- 4. Guardar

  const programa = () => bloco("4. Guarde como programa", suave("Este é o código do que você fez."), el("pre", { class: "resposta" }, visto.codigo),
    el("form", { class: "barra-de-uso", onsubmit: async (e) => {
      e.preventDefault();
      try {
        const r = await pedir("/api/acao", { projeto: p.pasta, acao: "dados", operacao: "programa", novo: new FormData(e.target).get("novo"), nome, passos, colunas: treino?.colunas, linha: treino?.linha });
        avisar(`${r.nome} foi salvo. Para rodar, use no terminal: ptg executar ${r.nome}`);
      } catch (erro) { avisar(erro.message, true); }
    } }, el("input", { name: "novo", required: true, value: `treino-${nome.split("/").at(-1).replace(/\.csv$/, "")}`, "aria-label": "Nome do programa", spellcheck: "false" }), el("button", { class: "botao principal" }, "Salvar programa")));

  // ---- Python e R

  const lugarDosProgramas = el("div", { class: "pilha" });
  const outros = el("section", { class: "bloco" }, el("details", { ontoggle: async (e) => {
    if (!e.target.open || lugarDosProgramas.childNodes.length) return;
    lugarDosProgramas.replaceChildren("Procurando…");
    try {
      const { python, r } = await ler(p, "pontes");
      const faltam = python ? Object.entries(python.bibliotecas).filter(([, v]) => !v).map(([n]) => n) : [];
      const exemplo = (linguagem, titulo) => nome && botao(`Criar exemplo em ${titulo}`, async () => {
        try { const x = await pedir("/api/acao", { projeto: p.pasta, acao: "dados", operacao: "exemplo", linguagem, nome }); avisar(`Pronto. Para rodar, use no terminal: ptg executar ${x.nome}`); } catch (erro) { avisar(erro.message, true); }
      });
      lugarDosProgramas.replaceChildren(
        el("p", {}, el("strong", {}, "Python"), python ? ` ${python.versao}` : " não encontrado. ", !python && el("a", { href: "https://www.python.org/downloads/", target: "_blank", rel: "noopener" }, "Página oficial")),
        python ? el("ul", {}, Object.entries(python.bibliotecas).map(([n, v]) => el("li", {}, `${n}: ${v ?? "falta instalar"}`))) : "",
        faltam.length ? el("div", {}, suave("O painel não instala bibliotecas. Se quiser, rode no terminal:"), el("code", {}, `${/\s/.test(python.programa) ? `"${python.programa}"` : python.programa} -m pip install ${faltam.join(" ")}`)) : "",
        el("p", {}, el("strong", {}, "R"), r ? ` ${r.versao}` : " não encontrado. ", !r && el("a", { href: "https://cran.r-project.org/", target: "_blank", rel: "noopener" }, "Página oficial")),
        el("div", { class: "acoes" }, python && exemplo("python", "Python"), r && exemplo("r", "R")));
    } catch (erro) { lugarDosProgramas.replaceChildren(el("p", { class: "falha" }, erro.message)); }
  } }, el("summary", {}, "Usar Python ou R"), suave("Só para contas que a linguagem não faz. O arquivo fica no projeto e tem uma função chamada principal."), lugarDosProgramas));

  function desenhar(manter = false) {
    const y = scrollY;
    corpo.replaceChildren(...tratar(), treinar(), programa());
    if (manter) scrollTo(0, y);
  }
  alvo.replaceChildren(escolher, situacao, corpo, outros);
  if (nome && ((await calcular()) || (passos.length && (await calcular([]))))) desenhar();
}
