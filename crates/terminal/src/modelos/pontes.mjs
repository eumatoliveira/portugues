// `rode`: usa um arquivo Python ou R do projeto. Os dados vão e voltam sem sair do computador.
// O outro programa não recebe as senhas do projeto. Nada é instalado sozinho.
import { spawn } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, extname, isAbsolute, join, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { desempacotar, emCsv, empacotar, tabela } from "./dados.mjs";
import { ajuste, fechar, semSenhas } from "./ia-conexao.mjs";
import { lerTabela } from "./ia.mjs";

const AQUI = dirname(fileURLToPath(import.meta.url));
const RAIZ = resolve(AQUI, "..", "..");
const TABELAS = join(RAIZ, "tabelas");
const WINDOWS = process.platform === "win32";
const ESPERA = 600_000;

/** Um ambiente `.venv` do projeto vem antes do Python do computador. */
export function pythons(raiz = RAIZ) {
  const pastas = [raiz, ...(basename(dirname(raiz)) === "output" ? [resolve(raiz, "..", "..")] : [])];
  const venvs = pastas.map((p) => join(p, ".venv", ...(WINDOWS ? ["Scripts", "python.exe"] : ["bin", "python"]))).filter((p) => existsSync(p));
  return [ajuste("PYTHON"), ...venvs, ...(WINDOWS ? ["python", "py"] : ["python3", "python"])].filter(Boolean);
}
/** No Windows, o instalador do R não coloca o Rscript no PATH. */
export function erres() {
  const base = join(process.env.ProgramFiles ?? "C:\\Program Files", "R");
  const versoes = WINDOWS && existsSync(base) ? readdirSync(base).filter((n) => n.startsWith("R-")).sort((a, b) => b.localeCompare(a, "en", { numeric: true })) : [];
  return [ajuste("RSCRIPT"), "Rscript", ...versoes.map((v) => join(base, v, "bin", "Rscript.exe")).filter((p) => existsSync(p))].filter(Boolean);
}

function abrir(programa, args, { entrada, saida, pasta }) {
  return new Promise((pronto) => {
    // Os textos do outro programa aparecem na tela. No MCP, a saída é só do protocolo.
    const filho = spawn(programa, args, { cwd: pasta, windowsHide: true, detached: !WINDOWS, stdio: ["pipe", saida, "pipe"], env: { MPLBACKEND: "Agg", ...semSenhas() } });
    let erros = "", demorou = false;
    const relogio = setTimeout(() => { demorou = true; fechar(filho); }, ESPERA);
    // Fora do Windows ele roda em outro grupo: Ctrl + C precisa chegar nele também.
    const sair = () => { fechar(filho); process.exit(130); };
    if (!WINDOWS) process.once("SIGINT", sair);
    const fim = (r) => { clearTimeout(relogio); process.removeListener("SIGINT", sair); pronto({ demorou, erros, ...r }); };
    filho.stderr.setEncoding("utf8").on("data", (d) => { erros = (erros + d).slice(-4000); });
    filho.stdin.on("error", () => {});
    filho.on("error", (e) => fim({ falta: ["ENOENT", "EINVAL", "EACCES"].includes(e.code), erros: e.message }));
    // 9009: no Windows, o `python` que só abre a loja.
    filho.on("close", (codigo) => fim({ codigo, falta: codigo === 9009 }));
    filho.stdin.end(entrada);
  });
}

/** O que cada coluna guarda, para o R não transformar "007" em 7. */
const classe = (valores) => {
  const l = valores.filter((v) => v !== "" && v !== null);
  return l.length && l.every((v) => typeof v === "number") ? "numeric" : l.length && l.every((v) => typeof v === "boolean") ? "logical" : "character";
};
const paraR = (v) => (typeof v === "boolean" ? (v ? "TRUE" : "FALSE") : v);

function gravarParaR(pasta, valores) {
  return valores.map((v, i) => {
    const tipo = Array.isArray(v) ? (v.colunas || v.some(Array.isArray) ? "tabela" : "lista") : "valor";
    const t = tipo === "tabela" ? tabela([...v], v.colunas ?? v[0].map((_, c) => `V${c + 1}`)) : tabela(tipo === "lista" ? v.map((x) => [x]) : [[v]], ["valor"]);
    writeFileSync(join(pasta, `${i + 1}.csv`), `${emCsv(tabela(t.map((l) => l.map(paraR)), t.colunas), false)}\n`);
    writeFileSync(join(pasta, `${i + 1}.classes`), `${t.colunas.map((_, c) => classe(t.map((l) => l[c]))).join("\n")}\n`);
    return tipo;
  });
}
function lerDoR(pasta) {
  const ler = (nome) => readFileSync(join(pasta, nome), "utf8").replace(/^\uFEFF/, "");
  const tipo = ler("tipo").trim();
  if (tipo === "nada") return null;
  if (tipo === "texto") return ler("resultado.txt").replace(/\r?\n$/, "");
  const classes = ler("classes").split(/\r?\n/);
  const lida = lerTabela(ler("resultado.csv"));
  const valor = (v, c) => {
    if (v === "" || v === "NA") return "";
    if (classes[c] === "numeric" || classes[c] === "integer") { const n = Number(v); return Number.isFinite(n) ? n : v === "NaN" ? "" : String(v); }
    return classes[c] === "logical" ? v === "TRUE" : String(v);
  };
  const linhas = lida.map((l) => l.map(valor));
  if (tipo === "tabela") return tabela(linhas, lida.colunas);
  return tipo === "lista" ? linhas.map((l) => l[0]) : linhas[0][0];
}

const PACOTES = { sklearn: "scikit-learn", cv2: "opencv-python", PIL: "pillow", yaml: "PyYAML", bs4: "beautifulsoup4" };

export function criarPontes({ falhar, texto }, destino) {
  return {
    rode: async (nome, valores, linha) => {
      const n = texto(nome), fim = extname(n).toLowerCase();
      if (fim !== ".py" && fim !== ".r") falhar("tipoDeCodigo", linha, n);
      const arquivo = resolve(TABELAS, n);
      if (isAbsolute(n) || !arquivo.startsWith(TABELAS + sep)) falhar("caminho", linha, n);
      if (!existsSync(arquivo)) falhar("semCodigo", linha, n);
      const pasta = join(RAIZ, "dados");
      mkdirSync(pasta, { recursive: true });
      const troca = mkdtempSync(join(tmpdir(), "ptg-rode-"));
      const python = fim === ".py";
      try {
        const entrada = python ? JSON.stringify(valores.map(empacotar)) : "";
        const tipos = python ? null : gravarParaR(troca, valores);
        const args = python ? ["-X", "utf8", "-B", join(AQUI, "ponte.py"), arquivo, troca] : ["--no-init-file", join(AQUI, "ponte.R"), arquivo, troca, ...tipos];
        let r = { falta: true }, usado;
        for (usado of python ? pythons() : erres()) {
          r = await abrir(usado, args, { entrada, saida: destino === "programa" ? "inherit" : process.stderr, pasta });
          if (!r.falta) break;
        }
        if (r.falta) falhar("semPrograma", linha, ...(python ? ["Python", "https://www.python.org/downloads/"] : ["R", "https://cran.r-project.org/"]));
        if (r.demorou) falhar("codigoDemorou", linha, n);
        const erro = join(troca, "erro.json");
        if (existsSync(erro)) {
          const e = JSON.parse(readFileSync(erro, "utf8"));
          if (e.tipo === "principal") falhar("semPrincipal", linha, n, python ? "def principal(dados):" : "principal <- function(dados) { … }");
          if (e.tipo === "biblioteca") {
            const comando = python ? `${/\s/.test(usado) ? `"${usado}"` : usado} -m pip install ${PACOTES[e.nome] ?? e.nome}` : `Rscript -e "install.packages('${e.nome}', repos='https://cloud.r-project.org')"`;
            falhar("semBiblioteca", linha, e.nome, comando);
          }
          falhar("codigoFalhou", linha, n, e.linha, String(e.mensagem).slice(0, 400));
        }
        const pronto = join(troca, python ? "resultado.json" : "tipo");
        if (!existsSync(pronto)) falhar("codigoFalhou", linha, n, null, r.erros.trim().slice(-400) || `código ${r.codigo}`);
        if (r.erros.trim()) console.error(r.erros.trim());
        return python ? desempacotar(JSON.parse(readFileSync(pronto, "utf8"))) : lerDoR(troca);
      } finally {
        rmSync(troca, { recursive: true, force: true, maxRetries: 5, retryDelay: 100 });
      }
    },
  };
}
