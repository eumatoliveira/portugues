// Encontra os projetos `.ptg` de uma pasta e lê os dados de cada um.
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { basename, join } from "node:path";

const PULAR = new Set(["output", "gerado", "node_modules", "target", "venv"]);
const NIVEIS = 4;

const ler = (caminho) => {
  try { return readFileSync(caminho, "utf8"); } catch { return ""; }
};
const listar = (pasta) => {
  try { return readdirSync(pasta, { withFileTypes: true }); } catch { return []; }
};
const entrar = (d) => d.isDirectory() && !d.name.startsWith(".") && !PULAR.has(d.name);

/** Pastas com `portugues.toml`, mais a própria pasta quando ela tem `.ptg` soltos. */
export function procurar(raiz) {
  const achados = [];
  const visitar = (pasta, nivel) => {
    const itens = listar(pasta);
    if (itens.some((d) => d.name === "portugues.toml")) return achados.push(pasta);
    if (itens.some((d) => d.isFile() && d.name.endsWith(".ptg"))) achados.push(pasta);
    if (nivel < NIVEIS) for (const d of itens) if (entrar(d)) visitar(join(pasta, d.name), nivel + 1);
  };
  visitar(raiz, 0);
  return achados;
}

/** Os mesmos arquivos que o compilador lê: fundo só com `portugues.toml`. */
export function fontes(pasta, fim = /\.ptg$/) {
  const fundo = existsSync(join(pasta, "portugues.toml"));
  const saida = [];
  const visitar = (atual) => {
    for (const d of listar(atual)) {
      const caminho = join(atual, d.name);
      if (d.isFile() && fim.test(d.name)) saida.push(caminho);
      else if (fundo && entrar(d)) visitar(caminho);
    }
  };
  visitar(pasta);
  return saida;
}

/** Muda quando qualquer arquivo do projeto muda, aparece ou some. */
export const retrato = (pasta) =>
  [...fontes(pasta, /\.(ptg|csv|txt|json|py|R|r)$/), join(pasta, "portugues.toml")]
    .map((f) => `${f}:${statSync(f, { throwIfNoEntry: false })?.mtimeMs ?? 0}`)
    .join("|");

const valor = (toml, chave) => {
  const texto = toml.match(new RegExp(`^\\s*${chave}\\s*=\\s*"((?:[^"\\\\]|\\\\.)*)"`, "m"))?.[1];
  return texto?.replace(/\\(["\\])/g, "$1");
};

export const APARENCIA = {
  cor: ["azul", "verde", "rosa", "roxo", "laranja"],
  tema: ["auto", "claro", "escuro"],
  fonte: ["sistema", "leitura", "codigo"],
  tamanho: ["normal", "grande"],
  animacoes: ["sim", "nao"],
};

/** Igual ao `apelido` do compilador: `Minha Loja` vira `minha-loja`. */
const apelidar = (nome) =>
  nome.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase()
    .split(/[^a-z0-9]+/).filter(Boolean).join("-") || "projeto";

export function descrever(pasta) {
  const toml = ler(join(pasta, "portugues.toml"));
  const nome = valor(toml, "nome")?.trim() || basename(pasta);
  const saida = join(pasta, "output", apelidar(nome));
  const env = ler(join(saida, ".env"));
  const arquivos = fontes(pasta);
  const tipos = { programa: 0, web: 0, api: 0, webhook: 0, mcp: 0 };
  for (const f of arquivos) tipos[basename(f).match(/\.(web|api|webhook|mcp)\.ptg$/)?.[1] ?? "programa"] += 1;
  let pacotes = 0;
  try { pacotes = Object.keys(JSON.parse(ler(join(saida, "package.json"))).dependencies ?? {}).length; } catch { /* ainda não gerado */ }
  return {
    pasta, nome, saida, tipos,
    arquivos: arquivos.length,
    gerado: existsSync(join(saida, ".ptg-gerados")),
    tamanho: arquivos.reduce((s, f) => s + (statSync(f, { throwIfNoEntry: false })?.size ?? 0), 0) + tamanhoDe(saida),
    porta: Number(env.match(/^PORTA=(\d+)/m)?.[1] ?? 4173),
    segredo: /^WEBHOOK_SEGREDO=.+/m.test(env),
    pacotes,
    faltamPacotes: pacotes > 0 && !existsSync(join(saida, "node_modules")),
    configuravel: toml !== "",
    aparencia: Object.fromEntries(Object.entries(APARENCIA).map(([c, v]) => [c, v.includes(valor(toml, c)) ? valor(toml, c) : v[0]])),
  };
}

const tamanhoDe = (pasta) =>
  listar(pasta).reduce((soma, d) => {
    const caminho = join(pasta, d.name);
    if (d.isDirectory()) return d.name === "node_modules" ? soma : soma + tamanhoDe(caminho);
    return soma + (statSync(caminho, { throwIfNoEntry: false })?.size ?? 0);
  }, 0);

/** Troca um valor de `[aparencia]` sem mexer no resto do arquivo. */
export function trocarAparencia(toml, novos) {
  let texto = toml.replace(/\r\n/g, "\n");
  if (!/^\s*\[apar[eê]ncia\]/m.test(texto)) texto = `${texto.trimEnd()}\n\n[aparencia]\n`;
  for (const [chave, opcoes] of Object.entries(APARENCIA)) {
    if (!opcoes.includes(novos[chave])) continue;
    const linha = new RegExp(`^(\\s*${chave}\\s*=\\s*)"[^"\\n]*"`, "m");
    texto = linha.test(texto)
      ? texto.replace(linha, `$1"${novos[chave]}"`)
      : texto.replace(/^(\s*\[apar[eê]ncia\].*)$/m, `$1\n${chave} = "${novos[chave]}"`);
  }
  return texto;
}

/** Troca ou cria uma linha `CHAVE=valor` do `.env`. */
export function trocarEnv(env, chave, novo) {
  const linha = new RegExp(`^${chave}=.*$`, "m");
  return linha.test(env) ? env.replace(linha, () => `${chave}=${novo}`) : `${env && !env.endsWith("\n") ? `${env}\n` : env}${chave}=${novo}\n`;
}
