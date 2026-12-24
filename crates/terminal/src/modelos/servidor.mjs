// Servidor do projeto: páginas em /, APIs em /api e webhooks em /webhooks.
// Usa só o Node.js. Para mudar a porta, defina PORTA no arquivo .env.
import { createHmac, timingSafeEqual } from "node:crypto";
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { createServer } from "node:http";
import { extname, join, relative, sep } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const RAIZ = fileURLToPath(new URL("..", import.meta.url));
if (existsSync(join(RAIZ, ".env"))) process.loadEnvFile(join(RAIZ, ".env"));
const PORTA = Number(process.env.PORTA ?? 4173);
const ENDERECO = process.env.ENDERECO ?? "127.0.0.1";
const DESENVOLVIMENTO = process.env.PTG_DESENVOLVIMENTO === "1";
const LIMITE = 1024 * 1024;
const TIPOS = {
  ".html": "text/html; charset=utf-8", ".css": "text/css; charset=utf-8", ".mjs": "text/javascript; charset=utf-8",
  ".map": "application/json", ".json": "application/json", ".svg": "image/svg+xml", ".png": "image/png",
  ".jpg": "image/jpeg", ".webp": "image/webp", ".ico": "image/x-icon", ".woff2": "font/woff2",
};

/** Lê as funções de src/api ou src/webhooks: { "calculadora/somar": função }. */
async function carregar(pasta) {
  const base = join(RAIZ, "src", pasta);
  const rotas = new Map();
  if (!existsSync(base)) return rotas;
  for (const nome of readdirSync(base, { recursive: true }).sort()) {
    if (!nome.endsWith(".mjs")) continue;
    const modulo = await import(pathToFileURL(join(base, nome)));
    for (const [funcao, dados] of Object.entries(modulo.$funcoes)) {
      const rota = `${nome.slice(0, -4).split(sep).join("/")}/${funcao}`.normalize("NFC");
      rotas.set(rota, { ...dados, explicar: modulo.$explicar });
    }
  }
  return rotas;
}
const grupos = { api: await carregar("api"), webhooks: await carregar("webhooks") };

function responder(res, estado, corpo) {
  res.writeHead(estado, { "content-type": "application/json; charset=utf-8" });
  res.end(JSON.stringify(corpo));
}

async function lerCorpo(req) {
  const partes = [];
  let total = 0;
  for await (const parte of req) {
    total += parte.length;
    if (total > LIMITE) return null;
    partes.push(parte);
  }
  return Buffer.concat(partes);
}

/** Confere a assinatura HMAC-SHA256 do webhook, no mesmo formato do GitHub. */
function assinaturaCerta(corpo, assinatura, segredo) {
  const esperada = Buffer.from(`sha256=${createHmac("sha256", segredo).update(corpo).digest("hex")}`);
  const recebida = Buffer.from(String(assinatura ?? ""));
  return esperada.length === recebida.length && timingSafeEqual(esperada, recebida);
}

/** Entregas de webhook já atendidas. Quem envia pode repetir a mesma entrega. */
const entregas = new Set();
const lembrarEntrega = (id) => {
  entregas.add(id);
  if (entregas.size > 1000) entregas.delete(entregas.values().next().value);
};

async function chamar(req, res, grupo, rota) {
  const funcao = grupos[grupo].get(rota);
  if (!funcao) return responder(res, 404, { erro: "Função não encontrada.", rotas: [...grupos[grupo].keys()] });
  if (req.method !== "POST") return responder(res, 405, { erro: "Use POST.", parametros: funcao.parametros });
  // O tipo JSON impede que outro site chame esta API pelo navegador.
  if (!String(req.headers["content-type"]).startsWith("application/json")) {
    return responder(res, 415, { erro: "Envie content-type: application/json." });
  }
  const corpo = await lerCorpo(req);
  if (!corpo) return responder(res, 413, { erro: "O envio passa de 1 MB." });
  if (grupo === "webhooks") {
    const segredo = process.env.WEBHOOK_SEGREDO;
    if (!segredo) return responder(res, 503, { erro: "Defina WEBHOOK_SEGREDO no arquivo .env." });
    if (!assinaturaCerta(corpo, req.headers["x-hub-signature-256"], segredo)) {
      return responder(res, 401, { erro: "Assinatura inválida." });
    }
    // O GitHub manda um `ping` quando o webhook é criado: não é um evento de verdade.
    if (req.headers["x-github-event"] === "ping") return responder(res, 200, { resultado: null });
  }
  const entrega = grupo === "webhooks" && req.headers["x-github-delivery"] ? `${rota} ${req.headers["x-github-delivery"]}` : null;
  if (entrega && entregas.has(entrega)) return responder(res, 200, { resultado: null, repetido: true });
  let dados;
  try {
    dados = JSON.parse(corpo.toString("utf8") || "{}");
  } catch {
    return responder(res, 400, { erro: "O corpo não é um JSON válido." });
  }
  const falta = funcao.parametros.filter((p) => !Object.hasOwn(Object(dados), p));
  if (falta.length) return responder(res, 400, { erro: `Faltou enviar: ${falta.join(", ")}.` });
  if (entrega) lembrarEntrega(entrega);
  try {
    const resultado = await funcao.executar(...funcao.parametros.map((p) => simples(dados[p])));
    responder(res, 200, { resultado: resultado ?? null });
  } catch (e) {
    entregas.delete(entrega); // Falhou: a mesma entrega pode tentar de novo.
    const erro = funcao.explicar(e);
    console.error(erro.codigo, erro.mensagem, `${erro.arquivo}:${erro.linha ?? "?"}`);
    responder(res, erro.codigo === "PTG-0599" ? 500 : 400, { erro: erro.mensagem, codigo: erro.codigo, linha: erro.linha });
  }
}

/** A linguagem não tem objetos: um objeto recebido vira texto JSON. */
function simples(v) {
  if (Array.isArray(v)) return v.map(simples);
  return v !== null && typeof v === "object" ? JSON.stringify(v) : (v ?? "");
}

const abertas = new Set();
const RECARREGAR = `const f = new EventSource("/ptg/avisos"); let caiu = false;
f.onerror = () => { caiu = true; }; f.onopen = () => { if (caiu) location.reload(); };`;

/** Regras de dados/site.json, que o painel muda: redirecionamentos, página de erro e manutenção. */
let regras = { lido: null };
function site() {
  const arquivo = join(RAIZ, "dados", "site.json");
  const lido = statSync(arquivo, { throwIfNoEntry: false })?.mtimeMs ?? 0;
  if (lido === regras.lido) return regras;
  try {
    regras = { ...(lido ? JSON.parse(readFileSync(arquivo, "utf8")) : {}), lido };
  } catch {
    console.error("O arquivo site.json não é um JSON válido.");
    regras = { ...regras, lido };
  }
  return regras;
}
const escapar = (t) => String(t).replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`);
function aviso(req, res, codigo, titulo, texto) {
  res.writeHead(codigo, {
    "content-type": TIPOS[".html"], "cache-control": "no-store", "x-content-type-options": "nosniff",
    "content-security-policy": "default-src 'self'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'", ...(codigo === 503 && { "retry-after": "300" }),
  });
  res.end(req.method === "HEAD" ? undefined : `<!doctype html><html lang="pt-BR"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>${escapar(titulo)}</title><link rel="stylesheet" href="/estilo.css"></head><body><main><h1>${escapar(titulo)}</h1><p>${escapar(texto)}</p></main></body></html>`);
}
/** Uma pessoa no navegador vê uma página. Um programa recebe JSON. */
function naoEncontrada(req, res) {
  if (!String(req.headers.accept).includes("text/html")) return responder(res, 404, { erro: "Página não encontrada." });
  const { erro } = site();
  aviso(req, res, 404, erro?.titulo || "Página não encontrada", erro?.texto || "Confira o endereço ou volte para o início.");
}

function pagina(req, res, caminho) {
  const publico = join(RAIZ, "public");
  let arquivo = join(publico, caminho);
  if (arquivo !== publico && relative(publico, arquivo).startsWith("..")) return responder(res, 404, { erro: "Não encontrado." });
  if (existsSync(arquivo) && statSync(arquivo).isDirectory()) arquivo = join(arquivo, "index.html");
  else if (!existsSync(arquivo) && existsSync(`${arquivo}.html`)) arquivo += ".html";
  if (!existsSync(arquivo)) return naoEncontrada(req, res);
  let conteudo = readFileSync(arquivo);
  if (DESENVOLVIMENTO && arquivo.endsWith(".html")) {
    conteudo = conteudo.toString("utf8").replace("</body>", '<script type="module" src="/ptg/recarregar.mjs"></script></body>');
  }
  res.writeHead(200, {
    "content-type": TIPOS[extname(arquivo)] ?? "application/octet-stream",
    "cache-control": "no-cache",
    "x-content-type-options": "nosniff",
    "content-security-policy": "default-src 'self'; img-src 'self' https: data:; object-src 'none'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'",
  });
  res.end(req.method === "HEAD" ? undefined : conteudo);
}

const servidor = createServer(async (req, res) => {
  // Ligado pelo painel: conta a ele cada pedido, para os gráficos.
  const inicio = performance.now();
  if (process.send && !req.url.startsWith("/ptg/") && !req.headers["x-ptg-vigia"]) {
    res.on("finish", () => process.connected && process.send({
      pedido: { metodo: req.method, caminho: req.url.split("?")[0], codigo: res.statusCode, ms: Math.round(performance.now() - inicio) },
    }));
  }
  try {
    const nome = String(req.headers.host).replace(/:\d+$/, "");
    if (ENDERECO === "127.0.0.1" && !["localhost", "127.0.0.1"].includes(nome)) {
      return responder(res, 403, { erro: "Endereço não permitido." });
    }
    let caminho;
    try {
      caminho = decodeURIComponent(new URL(req.url, "http://localhost").pathname).normalize("NFC");
    } catch {
      return responder(res, 400, { erro: "Endereço inválido." });
    }
    if (caminho === "/ptg/estado") {
      const funcoes = Object.entries(grupos).flatMap(([grupo, rotas]) => [...rotas].map(([rota, f]) => ({ grupo, rota, parametros: f.parametros })));
      return responder(res, 200, { ligado: true, api: [...grupos.api.keys()], webhooks: [...grupos.webhooks.keys()], funcoes });
    }
    if (DESENVOLVIMENTO && caminho === "/ptg/recarregar.mjs") {
      res.writeHead(200, { "content-type": TIPOS[".mjs"] });
      return res.end(RECARREGAR);
    }
    if (DESENVOLVIMENTO && caminho === "/ptg/avisos") {
      res.writeHead(200, { "content-type": "text/event-stream", "cache-control": "no-cache" });
      res.write("retry: 400\n\n");
      abertas.add(res);
      return res.on("close", () => abertas.delete(res));
    }
    const { manutencao, redirecionamentos = [] } = site();
    if (manutencao?.ligada && caminho !== "/estilo.css") {
      const texto = manutencao.texto || "Voltamos em alguns minutos.";
      return String(req.headers.accept).includes("text/html") ? aviso(req, res, 503, "Em manutenção", texto) : responder(res, 503, { erro: texto });
    }
    const regra = redirecionamentos.find((r) => r.de === caminho);
    if (regra) {
      // 308 e 307 mantêm o POST. 301 e 302 podem virar GET no caminho.
      const leitura = req.method === "GET" || req.method === "HEAD";
      res.writeHead(regra.permanente ? (leitura ? 301 : 308) : (leitura ? 302 : 307), { location: encodeURI(regra.para).replace(/%25([0-9a-f]{2})/gi, "%$1"), "cache-control": "no-cache" });
      return res.end();
    }
    const [, grupo, ...resto] = caminho.split("/");
    if (Object.hasOwn(grupos, grupo)) return await chamar(req, res, grupo, resto.join("/"));
    if (req.method !== "GET" && req.method !== "HEAD") return responder(res, 405, { erro: "Use GET." });
    pagina(req, res, caminho);
  } catch (e) {
    console.error(e);
    if (!res.headersSent) responder(res, 500, { erro: "Erro interno." });
  }
});

servidor.on("error", (e) => {
  console.error(e.code === "EADDRINUSE" ? `A porta ${PORTA} está em uso. Mude PORTA no arquivo .env.` : e.message);
  process.exit(1);
});
servidor.listen(PORTA, ENDERECO, () => console.log(`Ligado em http://localhost:${PORTA}`));

function desligar() {
  servidor.close(() => process.exit(0));
  servidor.closeAllConnections();
}
process.on("SIGINT", desligar);
process.on("SIGTERM", desligar);
if (DESENVOLVIMENTO) process.stdin.on("end", desligar).on("error", desligar).resume();
