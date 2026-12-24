// Arquivos, versões, variáveis, agenda e conselhos de um projeto.
import { createHash, createHmac, randomUUID } from "node:crypto";
import { existsSync, mkdirSync, readdirSync, readFileSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import * as banco from "./banco.mjs";
import { paraLixeira } from "./maquina.mjs";
import { fontes, trocarEnv } from "./projetos.mjs";

const ler = (caminho) => { try { return readFileSync(caminho, "utf8"); } catch { return ""; } };
/** Grava inteiro ou não grava: nunca deixa um arquivo pela metade. */
export function gravar(caminho, texto, opcoes = {}) {
  mkdirSync(dirname(caminho), { recursive: true });
  writeFileSync(`${caminho}.novo`, texto, opcoes);
  renameSync(`${caminho}.novo`, caminho);
}
const marca = (texto) => createHash("sha256").update(texto).digest("hex").slice(0, 16);

// ---- Arquivos: só os `.ptg` e o portugues.toml do projeto

const doProjeto = (pasta) => [...fontes(pasta), join(pasta, "portugues.toml")].filter((f) => existsSync(f));
const curto = (pasta, f) => relative(pasta, f).split(sep).join("/");
function achar(pasta, nome) {
  const f = doProjeto(pasta).find((x) => curto(pasta, x) === nome);
  if (!f) throw new Error("Este arquivo não existe mais.");
  return f;
}
const nomeDeArquivo = (nome) => {
  const limpo = String(nome ?? "").trim().normalize("NFC");
  if (!/^[\p{L}\p{N}_][\p{L}\p{N}_-]{0,59}(\.(web|api|webhook|mcp))?\.ptg$/u.test(limpo)) throw new Error("Use letras, números, _ ou - no nome, terminando em .ptg.");
  return limpo;
};

export const arquivos = (pasta) => doProjeto(pasta).map((f) => ({ nome: curto(pasta, f), tamanho: statSync(f).size, quando: statSync(f).mtimeMs }));
export function lerArquivo(pasta, nome) {
  const texto = readFileSync(achar(pasta, nome), "utf8");
  return { nome, texto, marca: marca(texto) };
}

/** `operacao`: "salvar", "criar", "renomear" ou "apagar". */
export async function mudarArquivo(pasta, { operacao, nome, texto = "", marca: lida, novo }) {
  if (operacao === "criar") {
    const alvo = join(pasta, nomeDeArquivo(nome));
    if (existsSync(alvo)) throw new Error("Já existe um arquivo com esse nome.");
    return gravar(alvo, String(texto));
  }
  const f = achar(pasta, nome);
  if (operacao === "salvar") {
    // Outro programa mudou o arquivo depois que a página o leu: não apaga o trabalho dele.
    if (marca(readFileSync(f, "utf8")) !== lida) throw new Error("Este arquivo mudou fora do painel. Copie seu texto, abra o arquivo de novo e refaça a mudança.");
    return gravar(f, String(texto));
  }
  if (!f.endsWith(".ptg")) throw new Error("O portugues.toml não pode ser apagado nem trocar de nome aqui.");
  if (operacao === "renomear") {
    const alvo = join(dirname(f), nomeDeArquivo(novo));
    if (existsSync(alvo) && alvo.toLowerCase() !== f.toLowerCase()) throw new Error("Já existe um arquivo com esse nome.");
    return renameSync(f, alvo);
  }
  if (operacao === "apagar") return paraLixeira(f);
  throw new Error("Ação desconhecida.");
}

// ---- Versões: dados/versoes/<data>.json, uma por compilação certa com código diferente

const VERSOES = 50;
const VERSAO = /^\d{4}-\d{2}-\d{2}T\d{2}-\d{2}-\d{2}-\d{3}\.json$/;
const pastaDasVersoes = (p) => join(p.saida, "dados", "versoes");
const nomesDasVersoes = (p) => (existsSync(pastaDasVersoes(p)) ? readdirSync(pastaDasVersoes(p)).filter((n) => VERSAO.test(n)).sort().reverse() : []);
const lerVersao = (p, nome) => JSON.parse(readFileSync(join(pastaDasVersoes(p), nome), "utf8"));
const codigoDe = (p) => Object.fromEntries(doProjeto(p.pasta).map((f) => [curto(p.pasta, f), readFileSync(f, "utf8")]));
const diferentes = (a, b) => [...new Set([...Object.keys(a), ...Object.keys(b)])].filter((n) => a[n] !== b[n]).sort();

export function guardarVersao(p) {
  if (!existsSync(p.saida)) return;
  const atual = codigoDe(p);
  const [ultima] = nomesDasVersoes(p);
  if (ultima && !diferentes(lerVersao(p, ultima), atual).length) return;
  gravar(join(pastaDasVersoes(p), `${new Date().toISOString().replace(/[:.]/g, "-").replace("Z", "")}.json`), JSON.stringify(atual));
  for (const velha of nomesDasVersoes(p).slice(VERSOES)) rmSync(join(pastaDasVersoes(p), velha), { force: true });
}

export function versoes(p) {
  const agora = codigoDe(p);
  const lidas = nomesDasVersoes(p).map((nome) => ({ nome, codigo: lerVersao(p, nome) }));
  return lidas.map(({ nome, codigo }, i) => ({
    nome, quando: Date.parse(nome.slice(0, 23).replace(/T(\d\d)-(\d\d)-(\d\d)-(\d{3})/, "T$1:$2:$3.$4Z")),
    mudou: lidas[i + 1] ? diferentes(codigo, lidas[i + 1].codigo) : Object.keys(codigo),
    diferente: diferentes(codigo, agora),
  }));
}

/** Volta o código para uma versão. Antes, guarda o código como ele está. */
export function voltarVersao(p, nome) {
  if (!nomesDasVersoes(p).includes(nome)) throw new Error("Esta versão não existe.");
  const codigo = lerVersao(p, nome);
  guardarVersao(p);
  for (const [arquivo, texto] of Object.entries(codigo)) {
    const alvo = resolve(p.pasta, arquivo);
    if (!alvo.startsWith(resolve(p.pasta) + sep) || !/(\.ptg|^portugues\.toml)$/.test(arquivo)) throw new Error("Esta versão tem um arquivo que não é do projeto.");
    if (ler(alvo) !== texto) gravar(alvo, texto);
  }
  // Os arquivos criados depois já estão na versão que acabou de ser guardada.
  for (const f of fontes(p.pasta)) if (!Object.hasOwn(codigo, curto(p.pasta, f))) rmSync(f);
}

// ---- Variáveis do arquivo .env

const SECRETA = /SEGREDO|SENHA|TOKEN|CHAVE|SECRET|PASSWORD|KEY|CREDENCIA/i;
/** Lê como o Node: um valor sem aspas termina no #. */
const linhasDoEnv = (texto) => texto.split(/\r?\n/).flatMap((linha) => {
  const [, nome, resto] = linha.match(/^\s*(?:export\s+)?([A-Za-z_]\w*)\s*=\s*(.*)$/) ?? [];
  return nome ? [[nome, resto.match(/^(["'`])(.*?)\1/)?.[2] ?? resto.replace(/#.*$/, "").trim()]] : [];
});

/** Um valor secreto nunca volta para a página. */
export const variaveis = (p) => linhasDoEnv(ler(join(p.saida, ".env"))).map(([nome, valor]) => ({ nome, secreta: SECRETA.test(nome), vazia: valor === "", valor: SECRETA.test(nome) ? null : valor }));

export function mudarVariavel(p, { operacao, nome, valor, texto: colado }) {
  if (!p.gerado) throw new Error("Compile o projeto uma vez antes de criar variáveis.");
  if (operacao === "importar") {
    const pares = linhasDoEnv(String(colado ?? ""));
    if (!pares.length) throw new Error("Não achei nenhuma linha no formato NOME=valor.");
    const antes = ler(join(p.saida, ".env"));
    try {
      for (const [n, v] of pares) mudarVariavel(p, { operacao: "salvar", nome: n, valor: v });
    } catch (e) {
      gravar(join(p.saida, ".env"), antes, { mode: 0o600 });
      throw new Error(`${e.message} Nada foi salvo.`);
    }
    return;
  }
  if (!/^[A-Za-z_]\w{0,99}$/.test(String(nome))) throw new Error("Use só letras sem acento, números e _ no nome.");
  const arquivo = join(p.saida, ".env");
  const env = ler(arquivo);
  if (operacao === "apagar") return gravar(arquivo, env.replace(new RegExp(`^[ \\t]*(?:export[ \\t]+)?${nome}[ \\t]*=.*(?:\\r?\\n|$)`, "gm"), ""), { mode: 0o600 });
  const texto = String(valor ?? "");
  if (/[\r\n]/.test(texto) || texto.length > 5000) throw new Error("O valor precisa ficar em uma linha só.");
  if (nome === "PORTA" && !(Number(texto) >= 1024 && Number(texto) <= 65535)) throw new Error("A porta vai de 1024 a 65535.");
  const aspa = /^[\w./:@%+,=-]*$/.test(texto) ? "" : ["'", "`", '"'].find((a) => !texto.includes(a));
  if (aspa === undefined) throw new Error("O valor não pode ter os três tipos de aspas juntos.");
  gravar(arquivo, trocarEnv(env, nome, `${aspa}${texto}${aspa}`), { mode: 0o600 });
}

// ---- IA: para onde vão as perguntas

export const SERVICOS_DE_IA = ["", "openrouter", "opencode", "openai", "claude", "gemini", "outro", "assinatura-opencode", "assinatura-codex"];
const valoresDaIA = (p) => Object.fromEntries(linhasDoEnv(ler(join(p.saida, ".env"))));

/** A chave nunca volta para a página: só se ela existe. */
export function ia(p) {
  const v = valoresDaIA(p);
  const servico = v.IA_SERVICO === "local" ? "" : (v.IA_SERVICO ?? "");
  return { servico, modelo: v.IA_MODELO ?? "", endereco: v.IA_ENDERECO ?? "", temChave: Boolean(v.IA_CHAVE) };
}

export function mudarIA(p, { servico = "", modelo = "", endereco = "", chave = "" }) {
  if (!SERVICOS_DE_IA.includes(servico)) throw new Error("Escolha um dos serviços da lista.");
  const antes = ia(p);
  const usaEndereco = servico === "" || servico === "outro";
  const novo = usaEndereco ? String(endereco).trim() : "";
  if (servico === "outro" && !novo) throw new Error("Escreva o endereço do serviço.");
  // A chave de um serviço nunca vai para outro.
  const mesmoLugar = antes.servico === servico && antes.endereco === novo;
  const valores = { IA_SERVICO: servico, IA_MODELO: String(modelo).trim(), IA_ENDERECO: novo };
  if (chave || !mesmoLugar) valores.IA_CHAVE = String(chave).trim();
  const arquivo = join(p.saida, ".env");
  const texto = ler(arquivo);
  try {
    for (const [nome, valor] of Object.entries(valores)) mudarVariavel(p, { operacao: "salvar", nome, valor });
  } catch (e) {
    if (p.gerado) gravar(arquivo, texto, { mode: 0o600 });
    throw e;
  }
}

// ---- Chamar uma função do projeto ligado

export async function chamar(p, porta, { grupo, rota, dados }) {
  if (!["api", "webhooks"].includes(grupo) || !/^[\p{L}\p{N}_/-]+$/u.test(String(rota))) throw new Error("Função desconhecida.");
  const corpo = JSON.stringify(dados ?? {});
  const headers = { "content-type": "application/json" };
  if (grupo === "webhooks") {
    const segredo = linhasDoEnv(ler(join(p.saida, ".env"))).find(([n]) => n === "WEBHOOK_SEGREDO")?.[1];
    if (!segredo) throw new Error("Crie a senha dos webhooks em Configurações.");
    headers["x-hub-signature-256"] = `sha256=${createHmac("sha256", segredo).update(corpo).digest("hex")}`;
  }
  const inicio = performance.now();
  try {
    const r = await fetch(`http://127.0.0.1:${porta}/${grupo}/${rota.split("/").map(encodeURIComponent).join("/")}`, { method: "POST", headers, body: corpo, signal: AbortSignal.timeout(30_000) });
    const texto = await r.text();
    return { codigo: r.status, ms: Math.round(performance.now() - inicio), resposta: texto.slice(0, 100_000) };
  } catch (e) {
    throw new Error(e.name === "TimeoutError" ? "A função demorou mais de 30 segundos." : "O projeto não respondeu.");
  }
}

// ---- Agenda: dados/agenda.json

const arquivoDaAgenda = (p) => join(p.saida, "dados", "agenda.json");
export function agenda(p) {
  try { return JSON.parse(readFileSync(arquivoDaAgenda(p), "utf8")); } catch { return []; }
}
const guardarAgenda = (p, tarefas) => gravar(arquivoDaAgenda(p), JSON.stringify(tarefas, null, 2));

/** Próxima vez depois de `agora`, no horário do computador. `null`: não roda mais. */
export function proxima(quando, agora = Date.now()) {
  if (quando.tipo === "minutos") return agora + quando.cada * 60_000;
  if (quando.tipo === "uma") return Date.parse(quando.em) > agora ? Date.parse(quando.em) : null;
  const [h, m] = quando.hora.split(":").map(Number);
  for (let d = 0; d < 8; d++) {
    const dia = new Date(agora);
    dia.setDate(dia.getDate() + d);
    dia.setHours(h, m, 0, 0);
    if (dia.getTime() > agora && (quando.tipo === "dia" || dia.getDay() === quando.semana)) return dia.getTime();
  }
  return null;
}
function lerQuando(q = {}) {
  if (q.tipo === "minutos" && Number.isInteger(q.cada) && q.cada >= 1 && q.cada <= 1440) return { tipo: "minutos", cada: q.cada };
  if (q.tipo === "uma" && Date.parse(q.em) > Date.now()) return { tipo: "uma", em: String(q.em) };
  const hora = /^([01]\d|2[0-3]):[0-5]\d$/.test(q.hora) ? q.hora : null;
  if (hora && q.tipo === "dia") return { tipo: "dia", hora };
  if (hora && q.tipo === "semana" && [0, 1, 2, 3, 4, 5, 6].includes(q.semana)) return { tipo: "semana", hora, semana: q.semana };
  throw new Error(q.tipo === "uma" ? "Escolha uma data que ainda não passou." : "Escolha quando a tarefa roda.");
}

export function mudarAgenda(p, { operacao, id, tarefa = {} }) {
  if (!p.gerado) throw new Error("Compile o projeto uma vez antes de criar tarefas.");
  const tarefas = agenda(p);
  if (operacao === "criar") {
    const quando = lerQuando(tarefa.quando);
    const nome = String(tarefa.nome ?? "").trim().slice(0, 80);
    if (!nome) throw new Error("Dê um nome para a tarefa.");
    if (!["api", "webhooks"].includes(tarefa.grupo) || !tarefa.rota) throw new Error("Escolha uma função.");
    tarefas.push({ id: randomUUID(), nome, grupo: tarefa.grupo, rota: String(tarefa.rota), dados: tarefa.dados ?? {}, quando, ativa: true, proxima: proxima(quando), vezes: [] });
    return guardarAgenda(p, tarefas);
  }
  const t = tarefas.find((x) => x.id === id);
  if (!t) throw new Error("Esta tarefa não existe.");
  if (operacao === "apagar") return guardarAgenda(p, tarefas.filter((x) => x !== t));
  if (operacao !== "ligar" && operacao !== "pausar") throw new Error("Ação desconhecida.");
  t.ativa = operacao === "ligar";
  t.proxima = t.ativa ? proxima(t.quando) : null;
  if (t.ativa && !t.proxima) throw new Error("A data desta tarefa já passou.");
  guardarAgenda(p, tarefas);
}

/** Roda uma tarefa e anota o resultado. Com o projeto desligado, anota que não rodou. */
export async function rodarTarefa(p, porta, id) {
  const t = agenda(p).find((x) => x.id === id);
  if (!t) throw new Error("Esta tarefa não existe.");
  const vez = { quando: Date.now() };
  if (!porta) Object.assign(vez, { certo: false, texto: "O projeto estava desligado." });
  else {
    try {
      const r = await chamar(p, porta, t);
      Object.assign(vez, { certo: r.codigo < 400, texto: `Código ${r.codigo} em ${r.ms} ms: ${r.resposta.slice(0, 200)}` });
    } catch (e) {
      Object.assign(vez, { certo: false, texto: e.message });
    }
  }
  // A agenda pode ter mudado enquanto a função rodava: lê de novo antes de gravar.
  const tarefas = agenda(p);
  const atual = tarefas.find((x) => x.id === id);
  if (atual) { atual.vezes = [vez, ...atual.vezes].slice(0, 20); guardarAgenda(p, tarefas); }
  return vez;
}

/** Marca a próxima vez das tarefas que chegaram na hora e devolve os números delas. */
export function vencidas(p, agora = Date.now()) {
  if (!existsSync(arquivoDaAgenda(p))) return [];
  const tarefas = agenda(p);
  const chegaram = tarefas.filter((t) => t.ativa && t.proxima && t.proxima <= agora);
  if (!chegaram.length) return [];
  for (const t of chegaram) { t.proxima = proxima(t.quando, agora); if (!t.proxima) t.ativa = false; }
  guardarAgenda(p, tarefas);
  return chegaram.map((t) => t.id);
}

// ---- Conselhos: o que vale a pena olhar, do mais grave para o mais leve

const NIVEIS = ["erro", "atencao", "dica"];
export async function conselhos(p, v, maquina) {
  const lista = [];
  const dizer = (id, nivel, titulo, texto, aba, conserto) => lista.push({ id, nivel, titulo, texto, aba, conserto });
  const erros = (v?.erros ?? []).filter((e) => e.severity === 1).length;
  if (erros) dizer("codigo", "erro", "O código tem erros", `${erros === 1 ? "Há 1 erro" : `Há ${erros} erros`} na última compilação.`, "geral");
  if (p.faltamPacotes) dizer("pacotes", "erro", "Faltam pacotes do npm", "O projeto não liga sem eles. Use Instalar pacotes no Resumo.", "geral");
  if (p.tipos.webhook && !p.segredo) dizer("segredo", "erro", "Os webhooks estão sem senha", "Sem a senha, o projeto recusa todos os envios.", "configuracoes");
  if (maquina.disco.total && maquina.disco.livre / maquina.disco.total < 0.1) dizer("disco", "atencao", "O disco está quase cheio", "Menos de 10% livre. O banco pode parar de gravar.");
  const pedidos = (v?.registros ?? []).filter((r) => r.tipo === "pedido" && r.quando > Date.now() - 3_600_000);
  const ruins = pedidos.filter((r) => r.codigo >= 400).length;
  if (pedidos.length >= 10 && ruins / pedidos.length > 0.1) dizer("falhas", "atencao", "Muitos pedidos com erro", `${Math.round((ruins / pedidos.length) * 100)}% dos pedidos da última hora falharam.`, "registros");
  const tempos = pedidos.map((r) => r.ms).sort((a, b) => a - b);
  if (tempos.length >= 10 && tempos[Math.floor(tempos.length * 0.75)] > 1000) dizer("lento", "atencao", "O projeto está lento", "Um em cada quatro pedidos demora mais de 1 segundo.", "funcoes");
  if (agenda(p).some((t) => t.ativa) && v?.estado !== "ligado") dizer("agenda", "atencao", "Há tarefas marcadas e o projeto está desligado", "Elas só rodam com o projeto ligado.", "agenda");

  const { tabelas } = await banco.esquema(p.saida);
  for (const t of tabelas) {
    if (!t.colunas.some((c) => c.chave)) dizer(`chave-${t.nome}`, "atencao", `A tabela ${t.nome} não tem chave`, "Sem uma chave, linhas repetidas não são percebidas.", "tabelas");
    for (const c of t.colunas) if (c.liga && !c.indice) dizer(`indice-${t.nome}-${c.nome}`, "dica", `A ligação ${t.nome}.${c.nome} não tem índice`, "Com um índice, procurar por ela fica mais rápido.", "tabelas", { operacao: "criar-indice", tabela: t.nome, coluna: c.nome });
  }
  const linhas = tabelas.reduce((s, t) => s + t.linhas, 0);
  const [copia] = banco.copias(p.saida);
  if (linhas && !copia) dizer("copia", "atencao", "O banco não tem cópia", "Faça uma cópia para poder voltar se algo der errado.", "copias", { operacao: "copiar" });
  else if (linhas && Date.now() - copia.quando > 7 * 86_400_000) dizer("copia", "dica", "A última cópia tem mais de 7 dias", "Faça uma nova para não perder o que mudou.", "copias", { operacao: "copiar" });
  if (p.tipos.api) dizer("login", "dica", "A API não tem login", "Só este computador chega nela hoje. Antes de publicar na internet, coloque uma proteção na frente.");
  return lista.sort((a, b) => NIVEIS.indexOf(a.nivel) - NIVEIS.indexOf(b.nivel));
}
