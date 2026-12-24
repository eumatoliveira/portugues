#!/usr/bin/env node
/**
 * Cross-platform npm CLI wrapper for the Português compiler (`ptg`).
 * Wrapper npm multiplataforma para o compilador `ptg` da linguagem Português.
 *
 * Resolution order:
 * 1. Bundled native binary in `native/<platform>-<arch>/ptg(.exe)`
 * 2. Local workspace build in `../../target/{release,debug}/ptg(.exe)`
 * 3. On Windows (`win32`), bundled Linux binary `native/linux-x64/ptg` executed via WSL
 */

'use strict';

const fs = require('node:fs');
const path = require('node:path');
const { spawnSync } = require('node:child_process');

const pkgRoot = path.resolve(__dirname, '..');
const args = process.argv.slice(2);

function findDirectBinary() {
  const exe = process.platform === 'win32' ? 'ptg.exe' : 'ptg';
  const candidates = [
    path.join(pkgRoot, 'native', `${process.platform}-${process.arch}`, exe),
    // O Windows em ARM também roda programas x64.
    ...(process.platform === 'win32' ? [path.join(pkgRoot, 'native', 'win32-x64', exe)] : []),
    path.join(pkgRoot, '..', '..', 'target', 'release', exe),
    path.join(pkgRoot, '..', '..', 'target', 'debug', exe),
  ];
  return candidates.find((p) => fs.existsSync(p)) || null;
}

function toWslPath(winPath) {
  const abs = path.resolve(winPath);
  const drive = abs.slice(0, 1).toLowerCase();
  const rest = abs.slice(2).replace(/\\/g, '/');
  return `/mnt/${drive}${rest}`;
}

function quotePosix(s) {
  return "'" + String(s).replace(/'/g, "'\\''") + "'";
}

/** Um pacote feito no Windows ou baixado do Git pode chegar sem a permissão de rodar. */
function allowRun(binPath) {
  if (process.platform === 'win32') return;
  try {
    fs.accessSync(binPath, fs.constants.X_OK);
  } catch {
    try { fs.chmodSync(binPath, 0o755); } catch {
      console.error(`ERRO PTG-0902 — Falta a permissão para rodar o \`ptg\`. Use: chmod +x "${binPath}"`);
      process.exit(3);
    }
  }
}

function runDirect(binPath) {
  allowRun(binPath);
  const res = spawnSync(binPath, args, { stdio: 'inherit' });
  if (res.error) {
    console.error(`ERRO PTG-0902 — Falha ao executar ${binPath}: ${res.error.message}`);
    process.exit(3);
  }
  process.exit(res.status ?? 0);
}

function runViaWsl(linuxBin) {
  const wslBin = toWslPath(linuxBin);
  const wslCwd = toWslPath(process.cwd());
  const normalizedArgs = args.map((a) => (/^[A-Za-z]:[\\/]/.test(a) ? toWslPath(a) : a));
  const escapedArgs = normalizedArgs.map(quotePosix).join(' ');
  // O programa roda no Node.js do Windows: assim ele encontra a IA e os serviços ligados no Windows.
  const node = `PTG_NODE_WINDOWS=${quotePosix(toWslPath(process.execPath))}`;
  const cmd = `cd ${quotePosix(wslCwd)} && ${node} ${quotePosix(wslBin)} ${escapedArgs}`;
  const res = spawnSync('wsl', ['-e', 'bash', '-lc', cmd], { stdio: 'inherit' });
  if (res.error) {
    console.error(`ERRO PTG-0901 — WSL indisponível para executar o binário Linux: ${res.error.message}`);
    process.exit(3);
  }
  process.exit(res.status ?? 0);
}

// O painel roda no próprio sistema, para poder controlar o Docker e o PowerShell.
if (['painel', 'panel'].includes(args[0])) {
  const { status } = spawnSync(process.execPath, ['--disable-warning=ExperimentalWarning', path.join(pkgRoot, 'painel', 'servidor.mjs'), ...args.slice(1)], { stdio: 'inherit' });
  process.exit(status ?? 0);
}

const direct = findDirectBinary();
if (direct) {
  runDirect(direct);
} else if (process.platform === 'win32') {
  const wslBin = path.join(pkgRoot, 'native', 'linux-x64', 'ptg');
  if (fs.existsSync(wslBin)) {
    runViaWsl(wslBin);
  }
}

console.error('ERRO PTG-0901 — Binário `ptg` não encontrado para esta plataforma.');
console.error('Instale o pacote pronto: https://github.com/eumatoliveira/portugues/releases');
console.error('Ou compile: cargo build --release -p terminal');
process.exit(3);
