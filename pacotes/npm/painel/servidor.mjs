// Painel da linguagem Português: liga, desliga e configura projetos.
// Só responde neste computador e só aceita ações com a chave da página.
import { spawn } from "node:child_process";
import { randomBytes, timingSafeEqual } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { createConnection } from "node:net";
import { homedir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import * as banco from "./banco.mjs";
import * as tabelas from "./dados.mjs";
import { abrir, amostras, escolherPasta, instalar, maquina, medir, paraLixeira, programas, rodar, WINDOWS } from "./maquina.mjs";
import * as oficina from "./oficina.mjs";
import * as vigia from "./vigia.mjs";
import { descrever, procurar, retrato, trocarAparencia, trocarEnv } from "./projetos.mjs";

const PORTA = Number(process.env.PTG_PAINEL_PORTA ?? 4170);
const ENDERECO = `http://127.0.0.1:${PORTA}`;
const AQUI = dirname(fileURLToPath(import.meta.url));
const PTG = join(AQUI, "..", "bin", "ptg.cjs");
const GUARDADO = join(process.env.PTG_PAINEL_DADOS ?? join(homedir(), ".portugues"), "painel.json");
const CHAVE = randomBytes(24).toString("hex");

const args = process.argv.slice(2);
const semAbrir = args.includes("--sem-abrir");
const pedida = args.find((a) => !a.startsWith("--"));

// Já existe um painel ligado? Então só abre a página.
if (await fetch(`${ENDERECO}/ligado.js`).then((r) => r.ok, () => false)) {
  console.log(`O painel já está ligado em ${ENDERECO}`);
  if (!semAbrir) abrir(ENDERECO);
  process.exit(0);
}

const guardado = (() => {
  try { return JSON.parse(readFileSync(GUARDADO, "utf8")); } catch { return {}; }
})();
let raiz = [pedida && resolve(pedida), guardado.pasta, process.cwd()].find((p) => p && existsSync(p));

function guardar() {
  mkdirSync(dirname(GUARDADO), { recursive: true });
  // O VS Code lê a chave daqui para usar os botões Compilar e Desligar.
  writeFileSync(GUARDADO, JSON.stringify({ pasta: raiz, porta: PORTA, chave: CHAVE }), { mode: 0o600 });
}

/** Projetos com algo ligado ou com registros: pasta → situação. */
const vivos = new Map();
function vivo(pasta) {
  if (!vivos.has(pasta)) vivos.set(pasta, { estado: "desligado", registros: [], minutos: [], pedidos: 0, erros: [], filho: null, visto: "", fila: Promise.resolve() });
  return vivos.get(pasta);
}
/** `tipo`: "mensagem", "erro" ou "pedido". Um pedido também tem método, caminho, código e tempo. */
let numero = 0;
function anotar(v, registro) {
  v.registros.push({ n: ++numero, quando: Date.now(), ...registro });
  if (v.registros.length > 1000) v.registros.shift();
}
function registrar(v, texto, tipo = "mensagem") {
  for (const linha of String(texto).split(/\r?\n/)) if (linha.trim()) anotar(v, { tipo, texto: linha });
}

/** Um pedido que o projeto respondeu. Conta por minuto, na última hora. */
function contarPedido(v, { metodo, caminho, codigo, ms }) {
  anotar(v, { tipo: "pedido", metodo: String(metodo), caminho: String(caminho).slice(0, 500), codigo: Number(codigo), ms: Number(ms) });
  v.pedidos += 1;
  const minuto = Math.floor(Date.now() / 60_000);
  if (v.minutos.at(-1)?.minuto !== minuto) v.minutos.push({ minuto, certos: 0, erros: 0 });
  v.minutos.at(-1)[codigo >= 400 ? "erros" : "certos"] += 1;
  if (v.minutos.length > 60) v.minutos.shift();
}

/** Uma ação por vez em cada projeto. */
const emFila = (v, acao) => {
  const vez = v.fila.then(acao);
  v.fila = vez.catch(() => {});
  return vez;
};

async function compilar(p, v) {
  v.visto = retrato(p.pasta);
  const r = await rodar(process.execPath, [PTG, "compilar", p.pasta, "--formato", "json"], { timeout: 120_000 });
  try {
    v.erros = JSON.parse(r.saida);
  } catch {
    registrar(v, r.erros || r.saida, "erro");
    throw new Error((r.erros || "O compilador não respondeu.").trim());
  }
  const graves = v.erros.filter((e) => e.severity === 1).length;
  registrar(v, graves ? `${graves} erro(s) no código.` : "Compilado.", graves ? "erro" : "mensagem");
  if (!graves) oficina.guardarVersao(p);
  return graves === 0;
}
/** Gera de novo depois de uma mudança. Erros de código ficam em `erros`, para a página mostrar. */
async function refazer(p, v) {
  try {
    if (v.filho) await ACOES.compilar(p, v);
    else if (!(v.modo === "docker" && v.estado === "ligado")) await compilar(p, v);
  } catch (e) {
    if (!v.erros.some((x) => x.severity === 1)) throw e;
  }
  return { erros: v.erros };
}

const ocupada = (porta) =>
  new Promise((ok) => {
    const c = createConnection({ port: porta, host: "127.0.0.1" });
    c.once("connect", () => { c.destroy(); ok(true); }).once("error", () => ok(false));
  });
async function portaLivre(porta) {
  for (let n = porta; n < porta + 50; n++) if (!(await ocupada(n))) return n;
  throw new Error(`Não há porta livre perto de ${porta}.`);
}

async function ligarNode(p, v) {
  v.porta = await portaLivre(p.porta);
  const filho = spawn(process.execPath, ["--disable-warning=ExperimentalWarning", "src/servidor.mjs"], {
    cwd: p.saida, windowsHide: true, stdio: ["pipe", "pipe", "pipe", "ipc"],
    env: { ...process.env, PORTA: String(v.porta), PTG_DESENVOLVIMENTO: "1" },
  });
  Object.assign(v, { filho, modo: "node", estado: "ligando", desde: Date.now(), caiu: false });
  await new Promise((ok, erro) => {
    filho.stdout.on("data", (d) => { registrar(v, d); if (v.filho === filho) v.estado = "ligado"; ok(); });
    filho.stderr.on("data", (d) => registrar(v, d, "erro"));
    filho.on("message", (m) => { if (m?.pedido) contarPedido(v, m.pedido); });
    filho.once("error", erro);
    filho.once("exit", (codigo) => {
      if (v.filho === filho) Object.assign(v, { filho: null, estado: "erro", caiu: v.estado === "ligado" });
      registrar(v, `Desligado (código ${codigo ?? 0}).`);
      erro(new Error("O projeto não ligou. Veja os registros."));
    });
  });
}

const desligarNode = (v) =>
  new Promise((ok) => {
    const { filho } = v;
    if (!filho) return ok();
    v.filho = null;
    const forcar = setTimeout(() => filho.kill(), 3000);
    filho.once("exit", () => { clearTimeout(forcar); ok(); });
    filho.stdin.end();
  });

const compose = (p, resto, porta) =>
  rodar("docker", ["compose", ...resto], { cwd: p.saida, timeout: 600_000, env: { ...process.env, PORTA: String(porta ?? p.porta) } });

/** Serviços do compose.yaml além do próprio projeto: bancos, filas e outros. */
async function dependencias(p) {
  if (!docker.ligado || !existsSync(join(p.saida, "compose.yaml"))) return [];
  const r = await compose(p, ["config", "--services"]);
  return r.ok ? r.saida.split(/\s+/).filter((s) => s && s !== "app") : [];
}

const falhou = (v, r, texto) => {
  registrar(v, r.erros, "erro");
  v.estado = "erro";
  throw new Error(texto);
};

const ACOES = {
  async compilar(p, v) {
    if (v.modo === "docker" && v.estado === "ligado") return ACOES.docker(p, v);
    v.estado = "ligando";
    try {
      if (!(await compilar(p, v))) throw new Error("Há erros no código. Corrija e compile de novo.");
      p = descrever(p.pasta);
      if (p.faltamPacotes) throw new Error("Faltam pacotes do npm. Use o botão Instalar pacotes.");
      const extras = await dependencias(p);
      if (extras.length) {
        registrar(v, `Ligando dependências: ${extras.join(", ")}`);
        const r = await compose(p, ["up", "-d", "--wait", ...extras]);
        if (!r.ok) falhou(v, r, "Uma dependência não ligou. Veja os registros.");
      }
      await desligarNode(v);
      await ligarNode(p, v);
    } catch (e) {
      v.estado = v.filho ? "ligado" : "erro";
      throw e;
    }
  },
  async docker(p, v) {
    if (!docker.ligado) throw new Error("O Docker está desligado. Ligue em Computador.");
    await desligarNode(v);
    v.estado = "ligando";
    if (!(await compilar(p, v))) { v.estado = "erro"; throw new Error("Há erros no código. Corrija e compile de novo."); }
    p = descrever(p.pasta);
    v.porta = v.modo === "docker" && v.porta ? v.porta : await portaLivre(p.porta);
    registrar(v, "Montando o contêiner. A primeira vez demora mais.");
    const r = await compose(p, ["up", "-d", "--build"], v.porta);
    if (!r.ok) falhou(v, r, "O Docker não ligou o projeto. Veja os registros.");
    Object.assign(v, { modo: "docker", estado: "ligado", desde: Date.now() });
    registrar(v, `Ligado no Docker em http://localhost:${v.porta}`);
  },
  async desligar(p, v) {
    await desligarNode(v);
    if (docker.ligado && existsSync(join(p.saida, "compose.yaml"))) {
      const r = await compose(p, ["down"]);
      if (!r.ok) falhou(v, r, "O Docker não desligou o projeto. Veja os registros.");
    }
    Object.assign(v, { estado: "desligado", modo: null, caiu: false });
    registrar(v, "Desligado.");
  },
  async pacotes(p, v) {
    registrar(v, "Instalando pacotes do npm.");
    const [programa, base] = WINDOWS ? ["cmd.exe", ["/d", "/c", "npm"]] : ["npm", []];
    const r = await rodar(programa, [...base, "install", "--no-fund", "--no-audit"], { cwd: p.saida, timeout: 600_000 });
    registrar(v, r.saida + r.erros);
    if (!r.ok) throw new Error("O npm não terminou. Veja os registros.");
  },
  async desinstalar(p, v) {
    // Só apaga o que o compilador gerou. Os `.ptg` ficam onde estão.
    if (!p.gerado || basename(dirname(p.saida)) !== "output") throw new Error("Este projeto não tem nada gerado.");
    await ACOES.desligar(p, v);
    if (docker.ligado) await compose(p, ["down", "--rmi", "local"]);
    await paraLixeira(p.saida);
    vivos.delete(p.pasta);
  },
  async abrir(p) { abrir(p.saida); },
  async configurar(p, v, dados) {
    if (p.configuravel) {
      const arquivo = join(p.pasta, "portugues.toml");
      writeFileSync(arquivo, trocarAparencia(readFileSync(arquivo, "utf8"), dados.aparencia ?? {}));
    }
    if (p.gerado) {
      const arquivo = join(p.saida, ".env");
      let env = existsSync(arquivo) ? readFileSync(arquivo, "utf8") : "";
      const porta = Number(dados.porta);
      if (!Number.isInteger(porta) || porta < 1024 || porta > 65535) throw new Error("A porta vai de 1024 a 65535.");
      env = trocarEnv(env, "PORTA", porta);
      if (dados.segredo) env = trocarEnv(env, "WEBHOOK_SEGREDO", randomBytes(24).toString("hex"));
      writeFileSync(arquivo, env, { mode: 0o600 });
    }
    if (v.filho) await ACOES.compilar(descrever(p.pasta), v);
  },
  async arquivo(p, v, dados) {
    await oficina.mudarArquivo(p.pasta, dados);
    return refazer(descrever(p.pasta), v);
  },
  async dados(p, v, dados) {
    const { mudou, ...r } = await tabelas.mudar(p, dados);
    // Com o projeto ligado, a vigia dos arquivos já liga de novo.
    if (mudou && !v.filho) await refazer(descrever(p.pasta), v);
    return r;
  },
  async versao(p, v, dados) {
    oficina.voltarVersao(p, dados.versao);
    return refazer(descrever(p.pasta), v);
  },
  async variavel(p, v, dados) {
    oficina.mudarVariavel(p, dados);
    if (v.filho) await ACOES.compilar(descrever(p.pasta), v);
  },
  async ia(p, v, dados) {
    oficina.mudarIA(p, dados);
    if (v.filho) await ACOES.compilar(descrever(p.pasta), v);
  },
  async "testar-ia"(p) {
    if (!p.gerado) throw new Error("Compile o projeto uma vez antes de testar.");
    const r = await rodar(process.execPath, [join(AQUI, "testar-ia.mjs"), p.saida], { timeout: 200_000 });
    if (!r.ok) throw new Error(r.erros.trim().slice(0, 600) || "A IA não respondeu.");
    return { resposta: r.saida.trim().slice(0, 500) };
  },
  async site(p, v, dados) { vigia.mudarSite(p, dados); },
  async vigia(p, v, dados) { vigia.mudarAjustes(p, dados.ajustes); },
  async agenda(p, v, dados) { oficina.mudarAgenda(p, dados); },
  async banco(p, v, dados) {
    if (v.modo === "docker" && v.estado === "ligado") throw new Error("Desligue o projeto no Docker antes de editar o banco.");
    if (dados.operacao === "restaurar" && v.filho) throw new Error("Desligue o projeto antes de voltar uma cópia.");
    if (dados.operacao === "sql") return banco.sql(p.saida, dados.sql, dados.escrever === true);
    await banco.editar(p.saida, dados);
  },
};

const docker = { instalado: false, ligado: false, mudando: false };
async function verDocker() {
  const r = await rodar("docker", ["ps", "--format", '{{.Label "com.docker.compose.project.working_dir"}}|{{.Label "com.docker.compose.service"}}|{{.Ports}}'], { timeout: 8000 });
  docker.instalado = r.ok || r.codigo !== "ENOENT";
  docker.ligado = r.ok;
  const ativos = new Map(r.saida.split("\n").filter(Boolean).map((l) => {
    const [pasta, servico, portas] = l.split("|");
    return [`${resolve(pasta)}|${servico}`.toLowerCase(), Number(portas?.match(/:(\d+)->/)?.[1])];
  }));
  for (const p of lista()) {
    const porta = ativos.get(`${p.saida}|app`.toLowerCase());
    const v = vivos.get(p.pasta);
    if (porta && !v?.filho && v?.estado !== "ligando") Object.assign(vivo(p.pasta), { modo: "docker", estado: "ligado", porta, desde: v?.desde });
    else if (!porta && v?.modo === "docker" && v.estado === "ligado") Object.assign(v, { modo: null, estado: "desligado" });
  }
}

let cache = { quando: 0, projetos: [] };
function lista(nova = false) {
  if (nova || Date.now() - cache.quando > 3000) cache = { quando: Date.now(), projetos: procurar(raiz).map(descrever) };
  return cache.projetos;
}

let achados = [];
const verProgramas = async () => { achados = await programas(); };

function estado() {
  return {
    pasta: raiz, windows: WINDOWS, docker, programas: achados, maquina: maquina(raiz), amostras,
    projetos: lista().map((p) => {
      const v = vivos.get(p.pasta);
      const ligado = v?.estado === "ligado";
      return { ...p, estado: v?.estado ?? "desligado", modo: v?.modo ?? null, erros: v?.erros ?? [], alertas: [...(v?.alertas?.values() ?? [])], url: ligado ? `http://localhost:${v.porta}` : null, desde: ligado ? v.desde : null, pedidos: v?.pedidos ?? 0, minutos: v?.minutos ?? [] };
    }),
  };
}

// No Windows, `c:` e `C:` são o mesmo lugar.
const mesma = (a, b) => (WINDOWS ? a.toLowerCase() === String(b).toLowerCase() : a === b);
const projeto = (pasta) => {
  const p = lista(true).find((x) => mesma(x.pasta, pasta));
  if (!p) throw new Error("Este projeto não está na pasta escolhida.");
  return p;
};

/** Porta do projeto, só quando ele está ligado. */
const portaDe = (p) => { const v = vivos.get(p.pasta); return v?.estado === "ligado" ? v.porta : null; };

function mudarRaiz(pasta) {
  const nova = resolve(String(pasta));
  if (!statSync(nova, { throwIfNoEntry: false })?.isDirectory()) throw new Error("Esta pasta não existe.");
  raiz = nova;
  guardar();
  lista(true);
}

async function desligarTudo() {
  const falhas = [];
  await Promise.all([...vivos].map(async ([pasta, v]) => {
    if (v.estado === "desligado" && !v.filho) return;
    await emFila(v, () => ACOES.desligar(descrever(pasta), v)).catch((e) => falhas.push(`${basename(pasta)}: ${e.message}`));
  }));
  if (falhas.length) throw new Error(falhas.join(" "));
}

const ROTAS = {
  "GET /api/estado": () => estado(),
  "GET /api/registros": (q) => ({ linhas: vivos.get(q.get("projeto"))?.registros ?? [] }),
  "GET /api/banco": (q) => banco.ver(projeto(q.get("projeto")).saida, Object.fromEntries(q)),
  "GET /api/esquema": (q) => banco.esquema(projeto(q.get("projeto")).saida),
  "GET /api/copias": (q) => ({ copias: banco.copias(projeto(q.get("projeto")).saida) }),
  "GET /api/csv": (q) => banco.csv(projeto(q.get("projeto")).saida, q.get("tabela")),
  "GET /api/arquivos": (q) => ({ arquivos: oficina.arquivos(projeto(q.get("projeto")).pasta) }),
  "GET /api/arquivo": (q) => oficina.lerArquivo(projeto(q.get("projeto")).pasta, q.get("nome")),
  "GET /api/versoes": (q) => ({ versoes: oficina.versoes(projeto(q.get("projeto"))) }),
  "GET /api/variaveis": (q) => ({ variaveis: oficina.variaveis(projeto(q.get("projeto"))) }),
  "GET /api/ia": (q) => oficina.ia(projeto(q.get("projeto"))),
  "GET /api/tabelas-csv": (q) => ({ tabelas: tabelas.tabelas(projeto(q.get("projeto"))) }),
  "GET /api/conjuntos": (q) => tabelas.procurar(q.get("busca")),
  "GET /api/pontes": (q) => tabelas.programas(projeto(q.get("projeto"))),
  "POST /api/dados": (q, d) => tabelas.trabalhar(projeto(d.projeto), d),
  "GET /api/agenda": (q) => ({ tarefas: oficina.agenda(projeto(q.get("projeto"))) }),
  "GET /api/saude": (q) => {
    const p = projeto(q.get("projeto"));
    const v = vivos.get(p.pasta);
    return { ajustes: vigia.ajustes(p), saude: v?.saude ?? [], alertas: [...(v?.alertas?.values() ?? [])], ligado: v?.estado === "ligado" };
  },
  "GET /api/atividade": (q) => ({ atividade: vigia.atividade(projeto(q.get("projeto"))) }),
  "GET /api/espaco": (q) => ({ pastas: vigia.espaco(projeto(q.get("projeto"))) }),
  "GET /api/site": (q) => vigia.site(projeto(q.get("projeto"))),
  "GET /api/conselhos": async (q) => {
    const p = projeto(q.get("projeto"));
    return { conselhos: await oficina.conselhos(p, vivos.get(p.pasta), maquina(raiz)) };
  },
  "GET /api/funcoes": async (q) => {
    const porta = portaDe(projeto(q.get("projeto")));
    if (!porta) return { funcoes: null };
    const r = await fetch(`http://127.0.0.1:${porta}/ptg/estado`, { signal: AbortSignal.timeout(5000) }).then((x) => x.json());
    return { funcoes: r.funcoes ?? [] };
  },
  "POST /api/chamar": (q, d) => {
    const p = projeto(d.projeto);
    const porta = portaDe(p);
    if (!porta) throw new Error("Ligue o projeto antes de testar.");
    return oficina.chamar(p, porta, d);
  },
  "POST /api/tarefa": (q, d) => { const p = projeto(d.projeto); return oficina.rodarTarefa(p, portaDe(p), d.id); },
  "POST /api/pasta": (q, d) => mudarRaiz(d.pasta),
  "POST /api/escolher": async () => { const nova = await escolherPasta(raiz); if (nova) mudarRaiz(nova); },
  "POST /api/acao": async (q, d) => {
    // O VS Code pode pedir um projeto de outra pasta: o painel muda para ela.
    for (const outra of d.raiz ? [d.raiz, d.projeto] : []) if (!lista(true).some((p) => mesma(p.pasta, d.projeto))) mudarRaiz(outra);
    if (!Object.hasOwn(ACOES, d.acao)) throw new Error("Ação desconhecida.");
    const p = projeto(d.projeto);
    const v = vivo(p.pasta);
    const resposta = await emFila(v, () => ACOES[d.acao](p, v, d));
    lista(true);
    // Um SQL que só pediu confirmação ainda não mudou nada.
    const feito = vigia.frase(d.acao, d);
    if (feito) vigia.anotar(p, feito);
    return { ...resposta, url: v.estado === "ligado" ? `http://localhost:${v.porta}` : null };
  },
  "POST /api/desligar-tudo": desligarTudo,
  "POST /api/docker": async (q, d) => {
    docker.mudando = true;
    try {
      const r = await rodar("docker", ["desktop", d.ligar ? "start" : "stop"], { timeout: 180_000 });
      await verDocker();
      if (!r.ok && docker.ligado !== Boolean(d.ligar)) throw new Error(`O Docker não respondeu: ${r.erros.trim().slice(0, 200)}`);
    } finally {
      docker.mudando = false;
    }
  },
  "POST /api/instalar": (q, d) => instalar(Array.isArray(d.itens) ? d.itens : []),
  "POST /api/programas": verProgramas,
  "POST /api/fechar": async () => { await desligarTudo(); setTimeout(() => process.exit(0), 300); },
};

const ARQUIVOS = { "/": ["index.html", "text/html"], "/painel.css": ["painel.css", "text/css"] };
for (const nome of ["painel.js", "base.js", "graficos.js", "tabelas.js", "dados.js", "telas.js", "ia.js", "codigo.js", "vigia.js"]) ARQUIVOS[`/${nome}`] = [nome, "text/javascript"];
const chaveCerta = (c) => typeof c === "string" && c.length === CHAVE.length && timingSafeEqual(Buffer.from(c), Buffer.from(CHAVE));

const servidor = createServer(async (req, res) => {
  const responder = (codigo, corpo, tipo = "application/json") => {
    res.writeHead(codigo, {
      "content-type": `${tipo}; charset=utf-8`, "cache-control": "no-store", "x-content-type-options": "nosniff",
      "content-security-policy": "default-src 'self'; img-src 'self' data:; object-src 'none'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'",
    });
    res.end(tipo === "application/json" ? JSON.stringify(corpo) : corpo);
  };
  try {
    if (![`127.0.0.1:${PORTA}`, `localhost:${PORTA}`].includes(req.headers.host)) return responder(403, { erro: "Endereço não permitido." });
    const url = new URL(req.url, ENDERECO);
    if (url.pathname === "/ligado.js") {
      // A página output/painel.html usa este arquivo para saber que o painel ligou.
      return responder(200, "", "text/javascript");
    }
    if (Object.hasOwn(ARQUIVOS, url.pathname)) {
      const [nome, tipo] = ARQUIVOS[url.pathname];
      return responder(200, readFileSync(join(AQUI, nome), "utf8").replace("%CHAVE%", CHAVE), tipo);
    }
    const rota = `${req.method} ${url.pathname}`;
    if (!Object.hasOwn(ROTAS, rota)) return responder(404, { erro: "Não encontrado." });
    if (!chaveCerta(req.headers["x-ptg-chave"])) return responder(403, { erro: "Recarregue a página do painel." });
    let corpo = "";
    req.setEncoding("utf8");
    // Uma tabela enviada pode ter 20 MB.
    for await (const parte of req) if ((corpo += parte).length > 25e6) return responder(413, { erro: "Envio grande demais." });
    responder(200, (await ROTAS[rota](url.searchParams, corpo ? JSON.parse(corpo) : {})) ?? { certo: true });
  } catch (e) {
    responder(400, { erro: e.message });
  }
});

servidor.on("error", (e) => {
  console.error(e.code === "EADDRINUSE" ? `ERRO PTG-0905 — A porta ${PORTA} está em uso por outro programa.` : e.message);
  process.exit(3);
});
servidor.listen(PORTA, "127.0.0.1", () => {
  guardar();
  console.log(`Painel ligado em ${ENDERECO}\nPara fechar tudo, aperte Ctrl + C.`);
  if (!semAbrir) abrir(ENDERECO);
  verProgramas();
});

// Um passo começa só depois que o anterior termina.
const repetir = (acao, ms) => setTimeout(async () => { try { await acao(); } catch (e) { console.error(e.message); } repetir(acao, ms); }, ms);
medir();
setInterval(medir, 2000);
await verDocker().catch(() => {});
repetir(verDocker, 5000);
// Salvou um arquivo de um projeto ligado: compila e liga de novo.
repetir(async () => {
  for (const [pasta, v] of vivos) {
    if (!v.filho || retrato(pasta) === v.visto) continue;
    await emFila(v, () => ACOES.compilar(descrever(pasta), v)).catch((e) => registrar(v, e.message, "erro"));
  }
}, 700);

// Tarefas da agenda. Uma tarefa lenta não atrasa as outras.
repetir(() => {
  for (const p of lista()) for (const id of oficina.vencidas(p)) oficina.rodarTarefa(p, portaDe(p), id).catch((e) => registrar(vivo(p.pasta), e.message, "erro"));
}, 1000);

// Vigia: saúde e alertas dos projetos ligados ou que caíram.
repetir(() => Promise.all(lista().map(async (p) => {
  const v = vivos.get(p.pasta);
  if (!v) return;
  if (v.estado === "desligado") return void v.alertas?.clear();
  await vigia.vigiar(p, v, portaDe(p), () => emFila(v, () => ACOES[v.modo === "docker" ? "docker" : "compilar"](descrever(p.pasta), v)))
    .catch((e) => registrar(v, e.message, "erro"));
})), 2000);
repetir(async () => { for (const p of lista()) await vigia.copiaDoDia(p).catch((e) => registrar(vivo(p.pasta), e.message, "erro")); }, 60_000);

let saindo = false;
for (const sinal of ["SIGINT", "SIGTERM", "SIGHUP"]) {
  process.on(sinal, async () => {
    if (saindo) return;
    saindo = true;
    await desligarTudo().catch((e) => console.error(e.message));
    process.exit(0);
  });
}
