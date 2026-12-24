// Liga o projeto gerado e confere páginas, API, webhook e MCP.
// Uso: node servidor.mjs <pasta do projeto gerado>
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { createHmac } from "node:crypto";
import { request } from "node:http";
import { createInterface } from "node:readline";

const pasta = process.argv[2];
const PORTA = String(20000 + (process.pid % 20000));
const base = `http://127.0.0.1:${PORTA}`;
const ligar = (arquivo) => spawn(process.execPath, [`src/${arquivo}`], {
  cwd: pasta, stdio: ["pipe", "pipe", "inherit"],
  env: { ...process.env, PORTA, WEBHOOK_SEGREDO: "teste", PTG_DESENVOLVIMENTO: "1" },
});
const enviar = (rota, corpo, headers = {}) => fetch(base + rota, {
  method: "POST", body: typeof corpo === "string" ? corpo : JSON.stringify(corpo),
  headers: { "content-type": "application/json", ...headers },
});

const servidor = ligar("servidor.mjs");
try {
  await new Promise((ok, erro) => { servidor.stdout.once("data", ok); servidor.once("exit", erro); });

  const inicio = await (await fetch(base)).text();
  assert.match(inicio, /contador\.html/);
  assert.match(inicio, /ptg\/recarregar\.mjs/);
  assert.match(await (await fetch(`${base}/contador`)).text(), /id="mensagens"/);
  assert.equal((await fetch(`${base}/runtime/pagina.mjs`)).status, 200);
  assert.equal((await fetch(`${base}/..%2f..%2fpackage.json`)).status, 404);

  let r = await enviar("/api/contas/somar", { a: 2, b: 3 });
  assert.deepEqual([r.status, await r.json()], [200, { resultado: 5 }]);
  r = await enviar(`/api/contas/${encodeURIComponent("média")}`, { notas: [7, 8.5, 10] });
  assert.deepEqual(await r.json(), { resultado: 8.5 });
  assert.equal((await enviar(`/api/contas/${encodeURIComponent("média")}`, { notas: [] })).status, 400);
  assert.equal((await enviar("/api/contas/somar", { a: 2 })).status, 400);
  assert.equal((await enviar("/api/contas/somar", "{")).status, 400);
  assert.equal((await enviar("/api/contas/nada", {})).status, 404);
  assert.equal((await enviar("/api/contas/somar", { a: 1, b: 1 }, { "content-type": "text/plain" })).status, 415);
  assert.equal((await fetch(`${base}/api/contas/somar`)).status, 405);
  const outroNome = await new Promise((ok) => request(base, { headers: { host: "site.exemplo" } }, (x) => ok(x.resume().statusCode)).end());
  assert.equal(outroNome, 403);

  const corpo = JSON.stringify({ pedido: 7 });
  const assinatura = `sha256=${createHmac("sha256", "teste").update(corpo).digest("hex")}`;
  assert.equal((await enviar("/webhooks/avisos/chegou", corpo)).status, 401);
  r = await enviar("/webhooks/avisos/chegou", corpo, { "x-hub-signature-256": assinatura });
  assert.deepEqual([r.status, await r.json()], [200, { resultado: 1 }]);
  r = await enviar("/webhooks/avisos/chegou", corpo, { "x-hub-signature-256": assinatura });
  assert.deepEqual(await r.json(), { resultado: 2 }, "o banco guarda entre chamadas");

  // Exemplo oficial da documentação do GitHub: mesma senha, mesmo texto, mesma assinatura.
  assert.equal(createHmac("sha256", "It's a Secret to Everybody").update("Hello, World!").digest("hex"), "757107ea0eb2509fc211221cce984b8a37570b6d7586c22c46f4379c8b043e17");
  const entrega = { "x-hub-signature-256": assinatura, "x-github-delivery": "abc" };
  assert.deepEqual(await (await enviar("/webhooks/avisos/chegou", corpo, entrega)).json(), { resultado: 3 });
  assert.equal((await (await enviar("/webhooks/avisos/chegou", corpo, entrega)).json()).repetido, true, "a mesma entrega não roda duas vezes");
  assert.deepEqual(await (await enviar("/webhooks/avisos/chegou", corpo, { ...entrega, "x-github-delivery": "2", "x-github-event": "ping" })).json(), { resultado: null });

  servidor.stdin.end();
  await new Promise((ok) => servidor.once("exit", ok));
} finally {
  servidor.kill();
}

const mcp = ligar("servidor-mcp.mjs");
try {
  const linhas = createInterface({ input: mcp.stdout })[Symbol.asyncIterator]();
  let id = 0;
  const pedir = async (method, params) => {
    mcp.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", id: ++id, method, params })}\n`);
    const resposta = JSON.parse((await linhas.next()).value);
    assert.equal(resposta.id, id);
    return resposta;
  };
  const versao = { "io.modelcontextprotocol/protocolVersion": "2026-07-28" };
  const _meta = { ...versao, "io.modelcontextprotocol/clientCapabilities": {} };
  assert.deepEqual((await pedir("server/discover", { _meta })).result.supportedVersions, ["2026-07-28"]);
  assert.equal((await pedir("tools/list", {})).error.code, -32602, "a versão é obrigatória");
  assert.equal((await pedir("tools/list", { _meta: versao })).error.code, -32602, "clientCapabilities é obrigatório");
  assert.equal((await pedir("ping", { _meta })).error.code, -32601);
  assert.ok((await pedir("tools/list", { _meta })).result._meta["io.modelcontextprotocol/serverInfo"].name);
  assert.equal((await pedir("initialize", { protocolVersion: "2025-06-18" })).result.protocolVersion, "2025-06-18");
  mcp.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n');
  const [ferramenta] = (await pedir("tools/list", { _meta })).result.tools;
  assert.equal(ferramenta.name, "ajuda_saudacao");
  assert.equal(ferramenta.description, "Cumprimenta alguém.");
  const uso = { name: "ajuda_saudacao", arguments: { nome: "Ana" }, _meta };
  assert.deepEqual((await pedir("tools/call", uso)).result.content, [{ type: "text", text: "Olá, Ana!" }]);
  assert.equal((await pedir("tools/call", { ...uso, arguments: {} })).result.isError, true);
  assert.equal((await pedir("tools/call", { ...uso, arguments: { nome: "Ana", outro: 1 } })).result.isError, true);
  assert.equal((await pedir("tools/call", { ...uso, arguments: { nome: { a: 1 } } })).result.isError, true);
  assert.equal((await pedir("tools/call", { ...uso, name: "x" })).error.code, -32602);
  assert.deepEqual((await pedir("ping", {})).result, {}, "depois de initialize, vale a conversa antiga");
  assert.equal((await pedir("tools/list", { _meta: { "io.modelcontextprotocol/protocolVersion": "1" } })).error.code, -32022);
} finally {
  mcp.kill();
}
console.log("ok");
