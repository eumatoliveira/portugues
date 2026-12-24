// Liga a linguagem ao terminal (Node.js): mostra textos e lê respostas.
import { mkdirSync, readSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { criarServicos } from "./ia-servicos.mjs";
import { criarNucleo } from "./nucleo.mjs";

/** @param {"programa" | "api" | "webhook" | "mcp"} destino onde o código roda */
export function ptg(idioma, arquivo, destino) {
  const nucleo = criarNucleo(idioma, arquivo);
  if (destino === "programa") {
    process.on("uncaughtException", (e) => {
      const { codigo, mensagem, linha } = nucleo.explicar(e);
      console.error(`${nucleo.frases.erro} ${codigo}\n  --> ${arquivo}${linha ? `:${linha}` : ""}\n${mensagem}`);
      process.exit(1);
    });
  }
  return {
    ...nucleo,
    ...criarServicos(nucleo),
    escreva: (...valores) => console.log(valores.map((v) => nucleo.texto(v)).join(" ")),
    titulo: (v) => console.log(`\n${nucleo.texto(v)}\n${"=".repeat(Array.from(nucleo.texto(v)).length)}`),
    limpe: () => { if (process.stdout.isTTY) console.clear(); },
    botao: (_nome, _acao, linha) => nucleo.falhar("botao", linha),
    guarde: (chave, valor, linha) => {
      abrirBanco(nucleo, linha)
        .prepare("INSERT INTO dados (chave, valor) VALUES (?, ?) ON CONFLICT (chave) DO UPDATE SET valor = excluded.valor")
        .run(nucleo.texto(chave), JSON.stringify(valor));
    },
    busque: (chave, padrao, linha) => {
      const achado = abrirBanco(nucleo, linha).prepare("SELECT valor FROM dados WHERE chave = ?").get(nucleo.texto(chave));
      return achado ? JSON.parse(achado.valor) : (padrao ?? nucleo.falhar("vazio", linha, nucleo.texto(chave)));
    },
    leia: (pergunta, linha) => {
      if (destino !== "programa") nucleo.falhar("pergunta", linha);
      if (pergunta !== undefined) process.stdout.write(nucleo.texto(pergunta).replace(/\S$/, "$& "));
      return lerLinha() ?? nucleo.falhar("fim", linha);
    },
  };
}

function lerLinha() {
  const bytes = [];
  const um = Buffer.alloc(1);
  for (;;) {
    let lidos = 0;
    try {
      lidos = readSync(0, um, 0, 1, null);
    } catch (e) {
      if (e.code === "EAGAIN") {
        Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 20);
        continue;
      }
      if (e.code !== "EOF") throw e;
    }
    if (lidos === 0 && bytes.length === 0) return null;
    if (lidos === 0 || um[0] === 10) return Buffer.from(bytes).toString("utf8").replace(/\r$/, "");
    bytes.push(um[0]);
  }
}

let banco;
/** Abre dados/banco.sqlite só quando o programa guarda ou busca algo. */
function abrirBanco(nucleo, linha) {
  if (banco) return banco;
  const sqlite = process.getBuiltinModule?.("node:sqlite");
  if (!sqlite) nucleo.falhar("banco", linha);
  mkdirSync(new URL("../../dados/", import.meta.url), { recursive: true });
  banco = new (sqlite.Database ?? sqlite.DatabaseSync)(fileURLToPath(new URL("../../dados/banco.sqlite", import.meta.url)));
  banco.exec("PRAGMA busy_timeout = 3000; CREATE TABLE IF NOT EXISTS dados (chave TEXT PRIMARY KEY, valor TEXT NOT NULL)");
  return banco;
}
