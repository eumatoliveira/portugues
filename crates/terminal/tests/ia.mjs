// Testa a parte da IA que lê arquivos e conversa com um modelo, com um servidor falso.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join } from "node:path";

const ptg = process.argv[2];
const pasta = mkdtempSync(join(tmpdir(), "ptg-ia-"));
const pedidos = [];
const servidor = createServer(async (req, res) => {
  let corpo = "";
  for await (const p of req) corpo += p;
  const dados = corpo ? JSON.parse(corpo) : null;
  pedidos.push({ url: req.url, dados, chave: req.headers.authorization });
  const responder = (codigo, v) => res.writeHead(codigo, { "content-type": "application/json" }).end(JSON.stringify(v));
  if (req.url === "/v1/models") return responder(200, { data: [{ id: "nomic-embed-text" }, { id: "falso" }] });
  if (req.url === "/v1/embeddings") return responder(200, { data: dados.input.map((t, index) => ({ index, embedding: [/gat|felino/i.test(t) ? 1 : 0, 0.1] })).reverse() });
  if (/recuse/.test(corpo)) return responder(429, { error: { message: "limite" } });
  return responder(200, { choices: [{ message: { content: ` Resposta de ${dados.model} ` } }] });
});
await new Promise((r) => servidor.listen(0, "127.0.0.1", r));

const rodar = (codigo, env = {}) =>
  new Promise((r) => {
    writeFileSync(join(pasta, "a.ptg"), codigo);
    const p = spawn(ptg, ["executar", "a.ptg"], {
      cwd: pasta,
      env: { ...process.env, IA_ENDERECO: `http://127.0.0.1:${servidor.address().port}/v1/`, IA_MODELO: "", IA_CHAVE: "", IA_MODELO_BUSCA: "", ...env },
    });
    let saida = "", erros = "";
    p.stdout.on("data", (d) => (saida += d));
    p.stderr.on("data", (d) => (erros += d));
    p.on("close", (codigo) => r({ saida: saida.trim(), erros, codigo }));
  });

try {
  writeFileSync(join(pasta, "notas.csv"), Buffer.from('nota;turma;situação\r\n7,5;"A; manhã";sim\r\n2;"diz ""oi""";não\r\n', "latin1"));
  writeFileSync(join(pasta, "manual.txt"), "Primeiro.\n\nSegundo.\n");
  let r = await rodar('escreva abra "notas.csv"\nescreva abra "manual.txt"\n');
  assert.equal(r.saida, '[[7.5 "A; manhã" "sim"] [2 "diz \\"oi\\"" "não"]]\n["Primeiro." "Segundo."]', r.erros);

  r = await rodar('escreva pergunte "Oi?"\n');
  assert.equal(r.saida, "Resposta de falso", r.erros);
  assert.deepEqual(pedidos.at(-1).dados.messages, [{ role: "user", content: "Oi?" }]);
  assert.equal(pedidos.at(-1).chave, undefined);

  r = await rodar('função responder p\n    retorne pergunte p ["O gato é preto"]\nescreva responder "Cor?"\n', { IA_MODELO: "meu", IA_CHAVE: "abc" });
  assert.equal(r.saida, "Resposta de meu", r.erros);
  assert.match(pedidos.at(-1).dados.messages[0].content, /O gato é preto/);
  assert.equal(pedidos.at(-1).chave, "Bearer abc");

  r = await rodar('escreva encontre "felino" ["carro" "gatinho"]\n', { IA_MODELO_BUSCA: "vetores" });
  assert.match(r.saida, /^\["gatinho"/, r.erros);

  r = await rodar('escreva "a"\nescreva pergunte "recuse"\n');
  assert.match(r.erros, /PTG-0520[^]*a\.ptg:2[^]*429[^]*limite/);
  r = await rodar('escreva pergunte "Oi"\n', { IA_ENDERECO: "http://127.0.0.1:9/v1" });
  assert.match(r.erros, /PTG-0520[^]*Ollama/);
  r = await rodar('escreva abra "nada.csv"\n');
  assert.match(r.erros, /PTG-0516/);
  assert.equal(r.codigo, 3);
  assert.match(readFileSync(join(pasta, "output", pasta.split(/[\\/]/).at(-1).toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/-$/, ""), "interno/a.ptg"), "utf8"), /^language english\nprint\(open\("nada\.csv"\)\)/);
} finally {
  servidor.close();
  rmSync(pasta, { recursive: true, force: true });
}
