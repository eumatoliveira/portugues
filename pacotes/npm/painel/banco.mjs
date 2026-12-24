// Lê e muda dados/banco.sqlite. Só usa nomes de tabela e coluna que existem no banco.
import { copyFileSync, existsSync, mkdirSync, readdirSync, renameSync, rmSync, statSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { rodar } from "./maquina.mjs";

const POR_PAGINA = 50;
const LINHAS_SQL = 500;
const COPIAS_AUTOMATICAS = 20;
/** Tipos que a pessoa escolhe → tipo gravado no banco. */
export const TIPOS = { texto: "TEXT", inteiro: "INTEGER", decimal: "REAL", simnao: "BOOLEAN", data: "DATE" };

const aspas = (nome) => `"${nome.replaceAll('"', '""')}"`;
const caminho = (saida) => join(saida, "dados", "banco.sqlite");
const pastaDasCopias = (saida) => join(saida, "dados", "copias");

/** O Node vai trocar o nome DatabaseSync por Database. Vale o que existir. */
async function conectar(arquivo, opcoes = {}) {
  const sqlite = await import("node:sqlite");
  return new (sqlite.Database ?? sqlite.DatabaseSync)(arquivo, opcoes);
}

async function abrir(saida, criar = false) {
  const arquivo = caminho(saida);
  if (!existsSync(arquivo)) {
    if (!criar) return null;
    if (!existsSync(saida)) throw new Error("Compile o projeto uma vez antes de criar tabelas.");
    mkdirSync(join(saida, "dados"), { recursive: true });
  }
  const db = await conectar(arquivo);
  db.exec("PRAGMA busy_timeout = 3000");
  return db;
}

const nomes = (db) =>
  db.prepare("SELECT name FROM sqlite_schema WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name").all().map((t) => t.name);

function colunas(db, tabela) {
  const ligadas = new Map(db.prepare(`PRAGMA foreign_key_list(${aspas(tabela)})`).all().map((f) => [f.from, f.table]));
  // Só a primeira coluna de um índice acelera a busca por ela.
  const indices = new Set(db.prepare(`PRAGMA index_list(${aspas(tabela)})`).all().map((i) => db.prepare(`PRAGMA index_info(${aspas(i.name)})`).get()?.name));
  return db.prepare(`PRAGMA table_info(${aspas(tabela)})`).all()
    .map((c) => ({ nome: c.name, tipo: c.type, chave: c.pk > 0, obrigatoria: c.notnull === 1, liga: ligadas.get(c.name) ?? null, indice: indices.has(c.name) }));
}

const visivel = (v) => (v instanceof Uint8Array ? "(arquivo)" : typeof v === "bigint" ? String(v) : v);
/** Tabelas criadas com WITHOUT ROWID não têm número de linha: só dá para ler. */
const temNumero = (db, tabela) => {
  try { db.prepare(`SELECT rowid FROM ${aspas(tabela)} LIMIT 0`); return true; } catch { return false; }
};

/** Todas as tabelas, com colunas, ligações e número de linhas. */
export async function esquema(saida) {
  const db = await abrir(saida);
  if (!db) return { tabelas: [], tamanho: 0 };
  try {
    return {
      tamanho: statSync(caminho(saida)).size,
      tabelas: nomes(db).map((nome) => ({ nome, colunas: colunas(db, nome), linhas: db.prepare(`SELECT count(*) AS n FROM ${aspas(nome)}`).get().n })),
    };
  } finally {
    db.close();
  }
}

/** Uma página de linhas, com busca e ordem. `tudo` devolve a tabela inteira. */
export async function ver(saida, { tabela, pagina = 0, busca = "", coluna = "", ordem = "", desc = "" }, tudo = false) {
  const db = await abrir(saida);
  if (!db) return { colunas: [], linhas: [], total: 0 };
  try {
    const existentes = nomes(db);
    const atual = existentes.includes(tabela) ? tabela : existentes[0];
    if (!atual) return { colunas: [], linhas: [], total: 0 };
    const cols = colunas(db, atual);
    const numerada = temNumero(db, atual);
    const procurar = busca ? cols.filter((c) => !coluna || c.nome === coluna) : [];
    // `instr` procura o texto como ele é: % e _ não têm significado especial.
    const onde = procurar.length ? `WHERE ${procurar.map((c) => `instr(lower(CAST(${aspas(c.nome)} AS TEXT)), lower(?)) > 0`).join(" OR ")}` : "";
    const valores = procurar.map(() => String(busca));
    const por = cols.some((c) => c.nome === ordem) ? aspas(ordem) : numerada ? "rowid" : aspas(cols[0].nome);
    const inicio = Math.max(0, Math.trunc(Number(pagina)) || 0) * POR_PAGINA;
    const linhas = db.prepare(`SELECT ${numerada ? 'rowid AS "#id", ' : ""}* FROM ${aspas(atual)} ${onde} ORDER BY ${por} ${desc ? "DESC" : "ASC"} LIMIT ? OFFSET ?`)
      .all(...valores, tudo ? -1 : POR_PAGINA, tudo ? 0 : inicio)
      .map((l) => ({ id: l["#id"] ?? null, valores: cols.map((c) => visivel(l[c.nome])) }));
    const total = db.prepare(`SELECT count(*) AS n FROM ${aspas(atual)} ${onde}`).get(...valores).n;
    return { tabela: atual, colunas: cols, linhas, total, porPagina: POR_PAGINA };
  } finally {
    db.close();
  }
}

/** A tabela inteira em CSV, no formato que o Excel em português abre. */
export async function csv(saida, tabela) {
  const { colunas: cols, linhas } = await ver(saida, { tabela }, true);
  const campo = (v) => {
    let texto = String(v ?? "");
    // Sem isto, o Excel executaria um texto que começa com = como fórmula.
    if (typeof v === "string" && /^[=+\-@\t]/.test(texto)) texto = `'${texto}`;
    return /[";\r\n]/.test(texto) ? `"${texto.replaceAll('"', '""')}"` : texto;
  };
  return { texto: `\uFEFF${[cols.map((c) => c.nome), ...linhas.map((l) => l.valores)].map((l) => l.map(campo).join(";")).join("\r\n")}\r\n` };
}

const nomeCerto = (nome) => {
  const limpo = String(nome ?? "").trim();
  if (!/^[\p{L}_][\p{L}\p{N}_ ]{0,59}$/u.test(limpo) || /^sqlite_/i.test(limpo)) throw new Error("Use um nome que começa com letra e só tem letras, números, espaço e _.");
  return limpo;
};

function novaColuna(db, { nome, tipo, liga }) {
  const inicio = aspas(nomeCerto(nome));
  if (liga) {
    if (!nomes(db).includes(liga)) throw new Error("A tabela ligada não existe.");
    const chaves = colunas(db, liga).filter((c) => c.chave);
    if (chaves.length !== 1) throw new Error(`A tabela ${liga} não tem uma chave única para ligar.`);
    return `${inicio} ${chaves[0].tipo} REFERENCES ${aspas(liga)} (${aspas(chaves[0].nome)})`;
  }
  if (!Object.hasOwn(TIPOS, tipo)) throw new Error("Escolha um tipo da lista.");
  return `${inicio} ${TIPOS[tipo]}`;
}

/** Cada operação recebe o banco, a tabela e os dados enviados. */
const LINHAS = {
  mudar(db, tabela, { id, coluna, valor }, preparar) {
    if (!colunas(db, tabela).some((c) => c.nome === coluna)) throw new Error("Esta coluna não existe.");
    db.prepare(`UPDATE ${aspas(tabela)} SET ${aspas(coluna)} = ? WHERE rowid = ?`).run(preparar(coluna, valor), Number(id));
  },
  criar(db, tabela, { valores }, preparar) {
    const usar = colunas(db, tabela).map((c) => c.nome).filter((c) => valores?.[c] !== undefined && valores[c] !== "");
    if (!usar.length) throw new Error("Preencha pelo menos um campo.");
    db.prepare(`INSERT INTO ${aspas(tabela)} (${usar.map(aspas).join(", ")}) VALUES (${usar.map(() => "?").join(", ")})`).run(...usar.map((c) => preparar(c, valores[c])));
  },
  /** Várias linhas de um CSV: entram todas ou nenhuma. */
  importar(db, tabela, { colunas: nomesDoCsv, linhas }, preparar) {
    const existentes = colunas(db, tabela).map((c) => c.nome);
    if (!Array.isArray(nomesDoCsv) || !nomesDoCsv.length || !Array.isArray(linhas) || !linhas.length) throw new Error("O arquivo está vazio.");
    const estranha = nomesDoCsv.find((c, i) => !existentes.includes(c) || nomesDoCsv.indexOf(c) !== i);
    if (estranha !== undefined) throw new Error(`A coluna “${estranha}” não existe na tabela ou está repetida.`);
    const pedido = db.prepare(`INSERT INTO ${aspas(tabela)} (${nomesDoCsv.map(aspas).join(", ")}) VALUES (${nomesDoCsv.map(() => "?").join(", ")})`);
    db.exec("BEGIN");
    let n = 0;
    try {
      for (const l of linhas) { n += 1; pedido.run(...nomesDoCsv.map((c, i) => preparar(c, l[i] ?? ""))); }
      db.exec("COMMIT");
    } catch (e) {
      db.exec("ROLLBACK");
      throw new Error(`Linha ${n + 1} do arquivo: ${explicar(e).message} Nada foi importado.`);
    }
  },
  "criar-indice"(db, tabela, { coluna }) {
    if (!colunas(db, tabela).some((c) => c.nome === coluna)) throw new Error("Esta coluna não existe.");
    db.exec(`CREATE INDEX IF NOT EXISTS ${aspas(`indice_${tabela}_${coluna}`)} ON ${aspas(tabela)} (${aspas(coluna)})`);
  },
  apagar: (db, tabela, { id }) => db.prepare(`DELETE FROM ${aspas(tabela)} WHERE rowid = ?`).run(Number(id)),
};
const FORMA = {
  "criar-coluna": (db, tabela, { coluna }) => db.exec(`ALTER TABLE ${aspas(tabela)} ADD COLUMN ${novaColuna(db, coluna ?? {})}`),
  "renomear-coluna": (db, tabela, { coluna, nome }) => db.exec(`ALTER TABLE ${aspas(tabela)} RENAME COLUMN ${aspas(String(coluna))} TO ${aspas(nomeCerto(nome))}`),
  "apagar-coluna": (db, tabela, { coluna }) => db.exec(`ALTER TABLE ${aspas(tabela)} DROP COLUMN ${aspas(String(coluna))}`),
  "renomear-tabela": (db, tabela, { nome }) => db.exec(`ALTER TABLE ${aspas(tabela)} RENAME TO ${aspas(nomeCerto(nome))}`),
  "apagar-tabela": (db, tabela) => db.exec(`DROP TABLE ${aspas(tabela)}`),
};

function explicar(e) {
  const m = e.message;
  if (/UNIQUE|PRIMARY KEY/.test(m) && /constraint/i.test(m)) return new Error("Já existe uma linha com esse valor na chave.");
  if (/NOT NULL/.test(m)) return new Error("Um campo obrigatório ficou vazio.");
  if (/FOREIGN KEY/.test(m)) return new Error("Este valor precisa existir na tabela ligada, ou outra tabela ainda usa esta linha.");
  if (/duplicate column/i.test(m)) return new Error("Já existe uma coluna com esse nome.");
  if (/already exists|another table/i.test(m)) return new Error("Já existe uma tabela com esse nome.");
  if (/cannot drop.*column|error in/i.test(m)) return new Error("Esta coluna não pode ser apagada: ela é chave ou está ligada a outra tabela.");
  if (/locked|busy/i.test(m)) return new Error("O banco está em uso. Tente de novo.");
  return e;
}

export async function editar(saida, dados) {
  const { operacao, tabela } = dados;
  if (operacao === "copiar") return copiar(saida);
  if (operacao === "restaurar") return restaurar(saida, dados.copia);
  const db = await abrir(saida, operacao === "criar-tabela");
  if (!db) throw new Error("Este projeto ainda não guardou nada.");
  try {
    if (operacao === "criar-tabela") {
      const lista = Array.isArray(dados.colunas) ? dados.colunas : [];
      db.exec(`CREATE TABLE ${aspas(nomeCerto(dados.nome))} (${["id INTEGER PRIMARY KEY", ...lista.map((c) => novaColuna(db, c))].join(", ")})`);
      return;
    }
    if (!nomes(db).includes(tabela)) throw new Error("Esta tabela não existe.");
    if (Object.hasOwn(FORMA, operacao)) {
      if (tabela === "dados") throw new Error("A linguagem usa a tabela dados. Só as linhas podem mudar.");
      if (operacao.startsWith("apagar")) copiarDe(db, saida, "automatica");
      return void FORMA[operacao](db, tabela, dados);
    }
    if (!Object.hasOwn(LINHAS, operacao)) throw new Error("Ação desconhecida.");
    // Na tabela da linguagem, cada valor é um JSON. Um texto comum vira texto JSON.
    LINHAS[operacao](db, tabela, dados, (c, v) => (tabela === "dados" && c === "valor" ? json(String(v)) : v === "" || v === null ? null : String(v)));
  } catch (e) {
    throw explicar(e);
  } finally {
    db.close();
  }
}

function json(texto) {
  try { return JSON.stringify(JSON.parse(texto)); } catch { return JSON.stringify(texto); }
}

// ---- Cópias de segurança: dados/copias/<data>-<manual|automatica>.sqlite

const COPIA = /^(\d{4}-\d{2}-\d{2}T\d{2}-\d{2}-\d{2}-\d{3})-(manual|automatica)\.sqlite$/;

export function copias(saida) {
  const pasta = pastaDasCopias(saida);
  if (!existsSync(pasta)) return [];
  return readdirSync(pasta).filter((n) => COPIA.test(n)).sort().reverse()
    .map((nome) => ({ nome, automatica: nome.includes("-automatica"), quando: statSync(join(pasta, nome)).mtimeMs, tamanho: statSync(join(pasta, nome)).size }));
}

function copiarDe(db, saida, tipo) {
  const pasta = pastaDasCopias(saida);
  mkdirSync(pasta, { recursive: true });
  const nome = `${new Date().toISOString().replace(/[:.]/g, "-").replace("Z", "")}-${tipo}.sqlite`;
  // Uma cópia interrompida no meio não pode parecer boa: só ganha o nome certo no fim.
  const parcial = join(pasta, "parcial");
  rmSync(parcial, { force: true });
  db.prepare("VACUUM INTO ?").run(parcial);
  renameSync(parcial, join(pasta, nome));
  // As cópias feitas pela pessoa ficam. Das automáticas, ficam as mais novas.
  for (const velha of copias(saida).filter((c) => c.automatica).slice(COPIAS_AUTOMATICAS)) rmSync(join(pasta, velha.nome), { force: true });
}

export async function copiar(saida, tipo = "manual") {
  const db = await abrir(saida);
  if (!db) throw new Error("Este projeto ainda não guardou nada.");
  try { copiarDe(db, saida, tipo); } finally { db.close(); }
}

/** Volta o banco para uma cópia. Antes, guarda como ele está agora. */
async function restaurar(saida, nome) {
  if (!copias(saida).some((c) => c.nome === nome)) throw new Error("Esta cópia não existe.");
  const origem = join(pastaDasCopias(saida), nome);
  const temporaria = `${caminho(saida)}.volta`;
  copyFileSync(origem, temporaria);
  try {
    if (existsSync(caminho(saida))) await copiar(saida, "automatica");
    // Um diário do banco antigo estragaria o banco que volta.
    for (const fim of ["-journal", "-wal", "-shm"]) rmSync(caminho(saida) + fim, { force: true });
    renameSync(temporaria, caminho(saida));
  } finally {
    rmSync(temporaria, { force: true });
  }
}

// ---- Editor SQL: roda em outro processo, para um comando lento não travar o painel.

export async function sql(saida, texto, escrever = false) {
  const comando = String(texto ?? "").trim();
  if (!comando) throw new Error("Escreva um comando SQL.");
  if (comando.length > 10_000) throw new Error("O comando é grande demais.");
  if (!existsSync(caminho(saida))) throw new Error("Este projeto ainda não guardou nada.");
  if (escrever) await copiar(saida, "automatica");
  const r = await rodar(process.execPath, ["--disable-warning=ExperimentalWarning", fileURLToPath(import.meta.url), "--sql"], {
    timeout: 10_000, env: { ...process.env, PTG_SQL: JSON.stringify({ arquivo: caminho(saida), comando, escrever }) },
  });
  if (!r.ok) throw new Error("O comando demorou mais de 10 segundos e foi parado.");
  const resposta = JSON.parse(r.saida);
  if (resposta.erro) throw new Error(resposta.erro);
  return resposta;
}

async function rodarSql({ arquivo, comando, escrever }) {
  const semNotas = comando.replace(/^(?:\s+|--[^\n]*(?:\n|$)|\/\*[\s\S]*?\*\/)+/, "");
  // Estes comandos criam ou trocam arquivos fora do banco do projeto.
  if (/^(attach|detach|vacuum)\b/i.test(semNotas)) return { erro: "ATTACH, DETACH e VACUUM não funcionam aqui." };
  const db = await conectar(arquivo, { readOnly: !escrever });
  try {
    db.exec("PRAGMA busy_timeout = 3000");
    const pedido = db.prepare(comando);
    if (comando.length > pedido.sourceSQL.length + 1 && comando.slice(pedido.sourceSQL.length).replace(/--[^\n]*|[\s;]/g, "")) return { erro: "Rode um comando de cada vez." };
    const inicio = performance.now();
    pedido.setReadBigInts(true);
    const linhas = [];
    let mais = false;
    for (const l of pedido.iterate()) {
      if (linhas.length === LINHAS_SQL) { mais = true; break; }
      linhas.push(l);
    }
    const numero = (v) => (typeof v === "bigint" && v >= Number.MIN_SAFE_INTEGER && v <= Number.MAX_SAFE_INTEGER ? Number(v) : visivel(v));
    const cols = linhas.length ? Object.keys(linhas[0]) : [];
    return {
      colunas: cols, linhas: linhas.map((l) => cols.map((c) => numero(l[c]))), mais, ms: Math.round(performance.now() - inicio),
      mudou: escrever ? Number(db.prepare("SELECT changes() AS n").get().n) : null,
    };
  } catch (e) {
    if (!escrever && /readonly|read-only/i.test(e.message)) return { confirmar: true };
    const { message } = explicar(e);
    return { erro: message };
  } finally {
    db.close();
  }
}

if (process.argv[2] === "--sql" && process.argv[1] === fileURLToPath(import.meta.url)) {
  console.log(JSON.stringify(await rodarSql(JSON.parse(process.env.PTG_SQL))));
}
