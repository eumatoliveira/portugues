// Faz uma pergunta curta com a IA escolhida no projeto. Uso: node testar-ia.mjs <pasta gerada>
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const { ptg } = await import(pathToFileURL(join(process.argv[2], "src", "runtime", "terminal.mjs")));
try {
  console.log(await ptg("pt", "IA", "api").pergunte("Responda só com a palavra: funcionou"));
} catch (e) {
  console.error(e.message);
  process.exitCode = 1;
}
