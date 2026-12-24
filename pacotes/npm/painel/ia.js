// Tela IA: escolhe para onde vão as perguntas e diz o que sai do computador.
import { avisar, bloco, botao, confirmar, el, executar, ler, pedir } from "./base.js";

const suave = (texto) => el("p", { class: "suave" }, texto);
const FORA = "Suas perguntas e textos saem deste computador e vão para";
/** `pede`: campos mostrados. `sai`: o que acontece com os dados. */
const SERVICOS = {
  "": { nome: "Neste computador (Ollama)", grupo: "Protegido", pede: ["modelo", "endereco"], exemplo: "Vazio: o primeiro instalado", sai: "Nada sai deste computador. Endereços de fora e modelos na nuvem são bloqueados." },
  "assinatura-opencode": { nome: "OpenCode, com a conta dele", grupo: "Assinatura", pede: ["modelo"], exemplo: "Vazio: o padrão do OpenCode", sai: `${FORA} o serviço escolhido no OpenCode. Ele roda sem poder ler arquivos nem usar o terminal. A conversa fica no histórico dele.`, entrar: "opencode auth login" },
  "assinatura-codex": { nome: "Codex, com a conta do ChatGPT", grupo: "Assinatura", pede: ["modelo"], exemplo: "Vazio: o padrão do Codex", sai: `${FORA} a OpenAI, com as suas instruções do Codex (AGENTS.md). Ele roda sem terminal e sem mudar arquivos.`, entrar: "codex login" },
  openrouter: { nome: "OpenRouter", grupo: "Chave de API", pede: ["modelo", "chave"], exemplo: "fornecedor/modelo", sai: `${FORA} o OpenRouter. O pedido só aceita empresas que declaram não guardar os dados nem usar em treino.` },
  opencode: { nome: "OpenCode Zen", grupo: "Chave de API", pede: ["modelo", "chave"], exemplo: "Nome do modelo", sai: `${FORA} o OpenCode.` },
  openai: { nome: "OpenAI", grupo: "Chave de API", pede: ["modelo", "chave"], exemplo: "Nome do modelo", sai: `${FORA} a OpenAI.` },
  claude: { nome: "Claude", grupo: "Chave de API", pede: ["modelo", "chave"], exemplo: "Nome do modelo", sai: `${FORA} a Anthropic. A assinatura Pro ou Max não funciona aqui: use uma chave.` },
  gemini: { nome: "Gemini", grupo: "Chave de API", pede: ["modelo", "chave"], exemplo: "Nome do modelo", sai: `${FORA} o Google.` },
  outro: { nome: "Outro endereço", grupo: "Chave de API", pede: ["modelo", "endereco", "chave"], exemplo: "Nome do modelo", sai: `${FORA} o endereço que você escrever. Ele precisa começar com https.` },
};

export async function telaIA(alvo, p) {
  if (!p.gerado) return alvo.replaceChildren(bloco("Compile primeiro", el("p", {}, "A escolha da IA fica na pasta gerada pela compilação.")));
  const agora = await ler(p, "ia");
  if (!alvo.isConnected) return;
  const denovo = () => telaIA(alvo, p).catch((e) => avisar(e.message, true));

  const lista = el("select", { name: "servico", onchange: () => mostrar() },
    ["Protegido", "Assinatura", "Chave de API"].map((g) => el("optgroup", { label: g }, Object.entries(SERVICOS).filter(([, s]) => s.grupo === g).map(([id, s]) => el("option", { value: id }, s.nome)))));
  lista.value = agora.servico;
  const campos = {
    modelo: el("input", { name: "modelo", value: agora.modelo, autocomplete: "off", spellcheck: "false" }),
    endereco: el("input", { name: "endereco", value: agora.endereco, autocomplete: "off", spellcheck: "false" }),
    chave: el("input", { name: "chave", type: "password", autocomplete: "off" }),
  };
  const linhas = Object.fromEntries(Object.entries({ modelo: "Modelo", endereco: "Endereço, terminado em /v1", chave: "Chave" }).map(([n, t]) => [n, el("label", {}, t, campos[n])]));
  const sai = el("p", { role: "status" });
  const entrar = el("div", {});
  function mostrar() {
    const s = SERVICOS[lista.value];
    const mesmo = lista.value === agora.servico;
    for (const [n, linha] of Object.entries(linhas)) linha.hidden = !s.pede.includes(n);
    campos.modelo.placeholder = s.exemplo;
    campos.endereco.placeholder = lista.value ? "https://exemplo.com/v1" : "Vazio: http://localhost:11434/v1";
    campos.chave.placeholder = mesmo && agora.temChave ? "Já guardada. Escreva só para trocar" : "";
    sai.textContent = s.sai;
    entrar.replaceChildren(...(s.entrar ? [suave("Entre na sua conta uma vez, no terminal:"), el("code", {}, s.entrar), suave("A assinatura é só para o seu uso. Não publique um projeto com ela.")] : []));
  }
  mostrar();

  const testar = botao("Testar", async () => {
    if (agora.servico && !(await confirmar("Fazer uma pergunta de teste?", "Uma frase curta vai para o serviço salvo. Pode ter um custo pequeno.", "Testar", "principal"))) return;
    testar.disabled = true;
    avisar("Esperando a IA responder…");
    try {
      const { resposta } = await pedir("/api/acao", { projeto: p.pasta, acao: "testar-ia" });
      avisar(`A IA respondeu: ${resposta}`);
    } catch (e) {
      avisar(e.message, true);
    } finally {
      testar.disabled = false;
    }
  });

  alvo.replaceChildren(
    el("form", { class: "bloco", onsubmit: async (e) => {
      e.preventDefault();
      const f = Object.fromEntries(new FormData(e.target));
      if (f.servico && f.servico !== agora.servico && !(await confirmar("Deixar os dados saírem?", SERVICOS[f.servico].sai, "Usar este serviço", "principal"))) return;
      if (await executar(p, "ia", f, "IA salva.")) denovo();
    } },
    el("label", {}, "Qual IA usar", lista), sai, linhas.endereco, linhas.chave, linhas.modelo, entrar,
    el("div", { class: "acoes" }, el("button", { class: "botao principal" }, "Salvar"), testar),
    suave("O teste usa o que está salvo. A chave fica só no arquivo .env do projeto, que não vai para o Git.")));
}
