// Liga a linguagem à página: título, mensagens, botões e perguntas.
import { desempacotar, empacotar } from "./dados.mjs";
import { criarNucleo } from "./nucleo.mjs";

const area = (id) => document.getElementById(id);

function criar(nome, classe, texto = "") {
  const e = document.createElement(nome);
  e.className = classe;
  e.textContent = texto; // textContent: o texto do programa nunca vira HTML.
  return e;
}

export function ptg(idioma, arquivo) {
  const nucleo = criarNucleo(idioma, arquivo);
  const { frases } = nucleo;

  const mostrarErro = (e) => {
    const { codigo, mensagem, linha } = nucleo.explicar(e);
    const caixa = criar("div", "alerta alerta-erro");
    caixa.setAttribute("role", "alert");
    caixa.append(criar("strong", "", `${frases.erro} ${codigo}`), criar("p", "", mensagem));
    caixa.append(criar("small", "", `${arquivo}${linha ? `:${linha}` : ""}`));
    area("mensagens").append(caixa);
  };
  addEventListener("error", (e) => mostrarErro(e.error ?? e.message));
  addEventListener("unhandledrejection", (e) => mostrarErro(e.reason));

  const escreva = (...valores) => {
    area("mensagens").append(criar("p", "mensagem", valores.map((v) => nucleo.texto(v)).join(" ")));
  };

  return {
    ...nucleo,
    abra: (_nome, linha) => nucleo.falhar("pagina", linha, "abra"),
    pergunte: (_pergunta, _textos, linha) => nucleo.falhar("pagina", linha, "pergunte"),
    rode: (_nome, _valores, linha) => nucleo.falhar("pagina", linha, "rode"),
    exporte: (_nome, _dados, linha) => nucleo.falhar("pagina", linha, "exporte"),
    escreva,
    mostre: (dados, linha) => area("mensagens").append(criar("pre", "mensagem tabela", nucleo.desenhar(dados, linha))),
    titulo: (v) => { document.title = area("titulo").textContent = nucleo.texto(v); },
    limpe: () => area("mensagens").replaceChildren(),
    // Na página, os dados ficam guardados neste navegador.
    guarde: (chave, valor) => localStorage.setItem(`ptg:${nucleo.texto(chave)}`, JSON.stringify(empacotar(valor))),
    busque: (chave, padrao, linha) => {
      const achado = localStorage.getItem(`ptg:${nucleo.texto(chave)}`);
      return achado === null ? (padrao ?? nucleo.falhar("vazio", linha, nucleo.texto(chave))) : desempacotar(JSON.parse(achado));
    },
    botao: (nome, acao) => {
      const botao = criar("button", "botao", nucleo.texto(nome));
      botao.type = "button";
      botao.addEventListener("click", async () => {
        if (botao.getAttribute("aria-disabled") === "true") return;
        botao.setAttribute("aria-disabled", "true");
        try {
          await acao();
        } catch (e) {
          mostrarErro(e);
        } finally {
          botao.removeAttribute("aria-disabled");
        }
      });
      area("acoes").append(botao);
    },
    leia: (pergunta) =>
      new Promise((responder) => {
        const texto = pergunta === undefined ? frases.campo : nucleo.texto(pergunta);
        const formulario = criar("form", "cartao pergunta");
        const rotulo = criar("label", "rotulo", texto);
        const campo = criar("input", "campo");
        campo.id = `campo-${crypto.getRandomValues(new Uint32Array(1))[0]}`;
        campo.autocomplete = "off";
        rotulo.htmlFor = campo.id;
        const enviar = criar("button", "botao", frases.enviar);
        formulario.append(rotulo, campo, enviar);
        formulario.addEventListener("submit", (e) => {
          e.preventDefault();
          formulario.remove();
          escreva(`${texto} ${campo.value}`);
          responder(campo.value);
        });
        area("perguntas").append(formulario);
        campo.focus();
      }),
  };
}
