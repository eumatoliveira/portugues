// Servidor MCP: assistentes de IA usam as funções dos arquivos `.mcp.ptg`.
// Especificação: https://modelcontextprotocol.io/specification/2026-07-28
import { readdirSync, readFileSync } from "node:fs";
import { basename, join, sep } from "node:path";
import { createInterface } from "node:readline";
import { fileURLToPath, pathToFileURL } from "node:url";

// A saída padrão é só do protocolo. O que o programa escreve vai para os registros.
console.log = console.error;

const RAIZ = fileURLToPath(new URL("..", import.meta.url));
const ATUAL = "2026-07-28";
const ANTIGAS = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
const CHAVE = "io.modelcontextprotocol/";
const pacote = JSON.parse(readFileSync(join(RAIZ, "package.json"), "utf8"));
const servidor = { name: pacote.name ?? basename(RAIZ), version: pacote.version ?? "1.0.0" };

const ferramentas = new Map();
const base = join(RAIZ, "src", "mcp");
for (const arquivo of readdirSync(base, { recursive: true }).sort()) {
  if (!arquivo.endsWith(".mjs")) continue;
  const modulo = await import(pathToFileURL(join(base, arquivo)));
  for (const [funcao, dados] of Object.entries(modulo.$funcoes)) {
    const nome = `${arquivo.slice(0, -4).split(sep).join("_")}_${funcao}`
      .normalize("NFD").replace(/[\u0300-\u036f]/g, "").replace(/[^A-Za-z0-9_-]/g, "_");
    ferramentas.set(nome, { ...dados, explicar: modulo.$explicar });
  }
}

const listar = () =>
  [...ferramentas].map(([name, f]) => ({
    name,
    description: f.descricao,
    inputSchema: {
      type: "object",
      properties: Object.fromEntries(f.parametros.map((p) => [p, { type: ["string", "number", "boolean", "array"] }])),
      required: f.parametros,
      additionalProperties: false,
    },
  }));

async function usar({ name, arguments: dados = {} }) {
  const f = ferramentas.get(name);
  if (!f) throw { code: -32602, message: `Unknown tool: ${name}` };
  const texto = (text, isError) => ({ content: [{ type: "text", text }], isError });
  const falta = f.parametros.filter((p) => !Object.hasOwn(dados, p));
  if (falta.length) return texto(`Faltou enviar: ${falta.join(", ")}.`, true);
  const sobra = Object.keys(dados).filter((p) => !f.parametros.includes(p));
  if (sobra.length) return texto(`Esta ferramenta não usa: ${sobra.join(", ")}.`, true);
  const errado = f.parametros.find((p) => !Array.isArray(dados[p]) && !["string", "number", "boolean"].includes(typeof dados[p]));
  if (errado) return texto(`${errado} precisa ser texto, número, verdadeiro/falso ou lista.`, true);
  try {
    const r = await f.executar(...f.parametros.map((p) => dados[p]));
    return texto(r === undefined ? "ok" : typeof r === "string" ? r : JSON.stringify(r), false);
  } catch (e) {
    const { codigo, mensagem } = f.explicar(e);
    return texto(`${codigo}: ${mensagem}`, true);
  }
}

/** Clientes antigos abrem a conversa com `initialize`. Os novos dizem a versão em cada pedido. */
let antigo = false;
async function atender({ method, params = {} }) {
  if (method === "initialize") {
    antigo = true;
    const pedida = params.protocolVersion;
    return { protocolVersion: ANTIGAS.includes(pedida) ? pedida : ANTIGAS[0], capabilities: { tools: {} }, serverInfo: servidor };
  }
  const versao = params._meta?.[`${CHAVE}protocolVersion`];
  if (versao === undefined && !antigo) throw { code: -32602, message: `Missing _meta ${CHAVE}protocolVersion` };
  if (versao !== undefined && versao !== ATUAL) {
    throw { code: -32022, message: "Unsupported protocol version", data: { supported: [ATUAL], requested: versao } };
  }
  if (versao && typeof params._meta[`${CHAVE}clientCapabilities`] !== "object") throw { code: -32602, message: `Missing _meta ${CHAVE}clientCapabilities` };
  const nova = versao ? { resultType: "complete", _meta: { [`${CHAVE}serverInfo`]: servidor } } : {};
  const guardar = versao ? { ttlMs: 0, cacheScope: "private" } : {};
  switch (method) {
    case "server/discover":
      return { ...nova, supportedVersions: [ATUAL], capabilities: { tools: {} }, ...guardar };
    case "ping":
      // A versão nova do protocolo não tem mais `ping`.
      if (!versao) return {};
      throw { code: -32601, message: "Method not found: ping" };
    case "tools/list": return { ...nova, tools: listar(), ...guardar };
    case "tools/call": return { ...nova, ...(await usar(params)) };
    default: throw { code: -32601, message: `Method not found: ${method}` };
  }
}

for await (const linha of createInterface({ input: process.stdin })) {
  if (!linha.trim()) continue;
  let pedido;
  let resposta;
  try {
    pedido = JSON.parse(linha);
    if (pedido?.id === undefined || pedido.method === undefined) continue; // notificação
    resposta = { result: await atender(pedido) };
  } catch (e) {
    const error = e instanceof SyntaxError ? { code: -32700, message: "Parse error" } : e.code ? e : { code: -32603, message: "Internal error" };
    resposta = { error };
  }
  process.stdout.write(`${JSON.stringify({ jsonrpc: "2.0", id: pedido?.id ?? null, ...resposta })}\n`);
}
