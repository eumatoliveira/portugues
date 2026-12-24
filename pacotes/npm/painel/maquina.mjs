// Informações do computador e programas necessários.
import { execFile, spawn } from "node:child_process";
import { existsSync, mkdirSync, renameSync, statfsSync } from "node:fs";
import { arch, cpus, freemem, hostname, release, totalmem, type, uptime, version } from "node:os";
import { basename, dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

export const WINDOWS = process.platform === "win32";
const MAC = process.platform === "darwin";
/** Com o programa do Windows no pacote, o WSL não é usado. */
const USA_WSL = WINDOWS && !existsSync(fileURLToPath(new URL("../native/win32-x64/ptg.exe", import.meta.url)));

/** Roda um programa sem shell. Nunca falha: devolve `ok: false`. */
export const rodar = (programa, args, opcoes = {}) =>
  new Promise((pronto) => {
    execFile(programa, args, { windowsHide: true, timeout: 20_000, maxBuffer: 8e6, ...opcoes }, (erro, saida, erros) =>
      pronto({ ok: !erro, codigo: erro ? erro.code : 0, saida: String(saida), erros: String(erros) || String(erro?.message ?? "") }));
  });

const powershell = (codigo, env = {}) =>
  rodar("powershell.exe", ["-NoProfile", "-STA", "-Command", codigo], { timeout: 0, env: { ...process.env, ...env } });

let antes = null;
function usoDaCpu() {
  const soma = cpus().reduce((s, { times: t }) => {
    const total = t.user + t.nice + t.sys + t.idle + t.irq;
    return { livre: s.livre + t.idle, total: s.total + total };
  }, { livre: 0, total: 0 });
  const total = soma.total - (antes?.total ?? 0);
  const uso = total > 0 ? 1 - (soma.livre - (antes?.livre ?? 0)) / total : 0;
  antes = soma;
  return Math.round(uso * 100);
}

/** Processador e memória em uso nos últimos 10 minutos, em porcentagem. */
export const amostras = [];
export function medir() {
  amostras.push({ quando: Date.now(), cpu: usoDaCpu(), memoria: Math.round((1 - freemem() / totalmem()) * 100) });
  if (amostras.length > 300) amostras.shift();
}

export function maquina(pasta) {
  let disco = { livre: 0, total: 0 };
  try {
    const d = statfsSync(pasta);
    disco = { livre: d.bavail * d.bsize, total: d.blocks * d.bsize };
  } catch { /* pasta removida */ }
  return {
    nome: hostname(), sistema: WINDOWS ? version() : `${type()} ${release()}`, arquitetura: arch(),
    cpu: cpus()[0]?.model.trim() ?? "", nucleos: cpus().length, usoCpu: amostras.at(-1)?.cpu ?? 0,
    memoria: { livre: freemem(), total: totalmem() }, disco, ligadaHa: uptime(),
  };
}

/** Programas que o painel sabe instalar. `instalar.ps1` tem a mesma lista. */
const PROGRAMAS = [
  { id: "node", nome: "Node.js", motivo: "Roda os projetos. Obrigatório.", site: "https://nodejs.org/pt/download", comando: ["node", "--version"], minimo: 22 },
  ...(USA_WSL ? [{ id: "wsl", nome: "Ubuntu no WSL", motivo: "Roda o compilador no Windows. Obrigatório.", comando: ["wsl.exe", "-e", "true"] }] : []),
  { id: "docker", nome: WINDOWS || MAC ? "Docker Desktop" : "Docker", motivo: "Só para ligar com Docker.", site: "https://docs.docker.com/get-started/get-docker/", comando: ["docker", "--version"] },
  { id: "vscode", nome: "VS Code", motivo: "Editor com cores e botões.", site: "https://code.visualstudio.com/download", comando: WINDOWS ? ["cmd.exe", "/d", "/c", "code --version"] : ["code", "--version"] },
];

export const programas = () =>
  Promise.all(PROGRAMAS.map(async ({ comando: [programa, ...args], minimo, ...p }) => {
    const r = await rodar(programa, args);
    const versao = r.saida.match(/\d+(\.\d+)+/)?.[0] ?? "";
    const antigo = Boolean(r.ok && minimo && Number(versao.split(".")[0]) < minimo);
    return { ...p, instalado: r.ok && !antigo, antigo, versao };
  }));

/** Abre a janela do sistema para escolher uma pasta. `null`: a pessoa desistiu. */
export async function escolherPasta(atual) {
  if (MAC) {
    // O caminho vai como argumento, nunca dentro do código.
    const r = await rodar("osascript", ["-e", "on run {atual}", "-e", 'POSIX path of (choose folder with prompt "Escolha a pasta dos seus projetos" default location (POSIX file atual))', "-e", "end run", atual], { timeout: 0 });
    return r.saida.trim() || null;
  }
  if (!WINDOWS) {
    for (const [programa, args] of [["zenity", ["--file-selection", "--directory", `--filename=${atual}/`]], ["kdialog", ["--getexistingdirectory", atual]]]) {
      const r = await rodar(programa, args, { timeout: 0 });
      if (r.codigo !== "ENOENT") return r.saida.trim() || null;
    }
    throw new Error("Este Linux não tem uma janela para escolher pastas. Escreva o caminho no campo.");
  }
  const r = await powershell(
    `[Console]::OutputEncoding = [Text.Encoding]::UTF8
     Add-Type -AssemblyName System.Windows.Forms
     $dono = New-Object System.Windows.Forms.Form -Property @{ TopMost = $true; ShowInTaskbar = $false }
     $janela = New-Object System.Windows.Forms.FolderBrowserDialog -Property @{ Description = 'Escolha a pasta dos seus projetos'; SelectedPath = $env:PTG_PASTA }
     if ($janela.ShowDialog($dono) -eq 'OK') { $janela.SelectedPath }`,
    { PTG_PASTA: atual });
  return r.saida.trim() || null;
}

/** Abre o PowerShell como administrador. O Windows pede a permissão. */
export async function instalar(ids) {
  if (!WINDOWS) throw new Error("A instalação automática só existe no Windows.");
  const itens = PROGRAMAS.map((p) => p.id).filter((id) => ids.includes(id));
  if (!itens.length) throw new Error("Marque pelo menos um programa.");
  const r = await powershell(
    `Start-Process powershell.exe -Verb RunAs -ArgumentList @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', ('"' + $env:PTG_SCRIPT + '"'), '-Itens', $env:PTG_ITENS)`,
    { PTG_SCRIPT: fileURLToPath(new URL("instalar.ps1", import.meta.url)), PTG_ITENS: itens.join(",") });
  if (!r.ok) throw new Error("O Windows não abriu como administrador. Nada foi instalado.");
}

/** Manda uma pasta ou um arquivo para a Lixeira. Sem Lixeira no sistema, move para .lixeira, ao lado. */
export async function paraLixeira(pasta) {
  if (!WINDOWS) {
    const r = MAC
      ? await rodar("osascript", ["-e", "on run {alvo}", "-e", 'tell application "Finder" to delete (POSIX file alvo as alias)', "-e", "end run", pasta])
      : await rodar("gio", ["trash", "--", pasta]);
    if (r.ok || !existsSync(pasta)) return;
    const lixeira = join(dirname(pasta), ".lixeira");
    mkdirSync(lixeira, { recursive: true });
    return renameSync(pasta, join(lixeira, `${basename(pasta)}-${Date.now()}`));
  }
  const r = await powershell(
    `Add-Type -AssemblyName Microsoft.VisualBasic
     $ErrorActionPreference = 'Stop'
     $tipo = if (Test-Path -LiteralPath $env:PTG_PASTA -PathType Container) { 'DeleteDirectory' } else { 'DeleteFile' }
     [Microsoft.VisualBasic.FileIO.FileSystem]::$tipo($env:PTG_PASTA, 'OnlyErrorDialogs', 'SendToRecycleBin')`,
    { PTG_PASTA: pasta });
  if (!r.ok) throw new Error("Não foi possível mover para a Lixeira. Feche os arquivos abertos dessa pasta.");
}

export function abrir(alvo) {
  const [programa, args] = WINDOWS ? ["explorer.exe", [alvo]] : [process.platform === "darwin" ? "open" : "xdg-open", [alvo]];
  spawn(programa, args, { stdio: "ignore", detached: true }).on("error", () => {}).unref();
}
