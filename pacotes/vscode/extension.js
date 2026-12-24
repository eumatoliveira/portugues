// Salvar gera o código. Compilar liga o projeto. Desligar para o servidor.
'use strict';
const vscode = require('vscode');
const { execFile, spawn } = require('node:child_process');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');

const WINDOWS = process.platform === 'win32';
const DADOS = path.join(os.homedir(), '.portugues', 'painel.json');
const eh = (doc) => doc?.languageId === 'ptg' && doc.uri.scheme === 'file';

/** Os argumentos são sempre fixos: nenhum nome de arquivo passa pelo cmd.exe. */
const comando = (...args) => {
  const ptg = vscode.workspace.getConfiguration('ptg').get('executavel') || 'ptg';
  return WINDOWS ? ['cmd.exe', ['/d', '/c', ptg, ...args]] : [ptg, args];
};

/** Pasta do projeto: a mais próxima com `portugues.toml`, ou a do arquivo. */
function raizDe(arquivo) {
  const pasta = path.dirname(arquivo);
  for (let p = pasta; ; p = path.dirname(p)) {
    if (fs.existsSync(path.join(p, 'portugues.toml'))) return p;
    if (p === path.dirname(p)) return pasta;
  }
}

function activate(contexto) {
  const erros = vscode.languages.createDiagnosticCollection('ptg');
  const barra = vscode.window.createStatusBarItem(vscode.StatusBarAlignment.Left, 10);
  const parar = vscode.window.createStatusBarItem(vscode.StatusBarAlignment.Left, 9);
  Object.assign(barra, { text: '$(play) Compilar', command: 'ptg.compilar', tooltip: 'Compila e liga o projeto' });
  Object.assign(parar, { text: '$(debug-stop) Desligar', command: 'ptg.desligar', tooltip: 'Desliga o projeto' });
  const mostrar = (editor) => { for (const b of [barra, parar]) if (eh(editor?.document)) b.show(); else b.hide(); };
  mostrar(vscode.window.activeTextEditor);

  const marcados = new Map();
  function marcar(raiz, lista) {
    for (const uri of marcados.get(raiz) ?? []) erros.delete(uri);
    const porArquivo = new Map();
    for (const e of lista) {
      const { start, end } = e.range;
      const d = new vscode.Diagnostic(new vscode.Range(start.line, start.character, end.line, end.character), e.message.replace(' | ', '\n'), e.severity - 1);
      Object.assign(d, { code: e.code, source: 'ptg' });
      const arquivo = path.join(raiz, e.file);
      porArquivo.set(arquivo, [...(porArquivo.get(arquivo) ?? []), d]);
    }
    marcados.set(raiz, [...porArquivo].map(([arquivo, ds]) => {
      const uri = vscode.Uri.file(arquivo);
      erros.set(uri, ds);
      return uri;
    }));
  }

  /** Uma compilação por vez. Salvar várias vezes seguidas gera só a última. */
  let gerando = null;
  let denovo = null;
  async function gerar(raiz) {
    if (gerando) { denovo = raiz; return gerando; }
    gerando = new Promise((ok) => {
      const [programa, args] = comando('compilar', '.', '--formato', 'json');
      execFile(programa, args, { cwd: raiz, windowsHide: true, timeout: 60000 }, (falha, saida, texto) => {
        try {
          marcar(raiz, JSON.parse(saida));
        } catch {
          vscode.window.showErrorMessage(`Não foi possível gerar o código. ${String(texto || falha?.message || '').trim().slice(0, 300)}`);
        }
        ok();
      });
    });
    await gerando;
    gerando = null;
    if (denovo) { const proxima = denovo; denovo = null; await gerar(proxima); }
  }

  const painelLigado = async () => {
    try {
      const { porta, chave } = JSON.parse(fs.readFileSync(DADOS, 'utf8'));
      const base = `http://127.0.0.1:${Number(porta)}`;
      return (await fetch(`${base}/ligado.js`)).ok ? { base, chave } : null;
    } catch { return null; }
  };
  async function painel(ligar) {
    let p = await painelLigado();
    if (p || !ligar) return p;
    const [programa, args] = comando('painel', '--sem-abrir');
    spawn(programa, args, { cwd: os.homedir(), detached: true, windowsHide: true, stdio: 'ignore' }).on('error', () => {}).unref();
    for (let i = 0; i < 40 && !p; i++) {
      await new Promise((ok) => setTimeout(ok, 300));
      p = await painelLigado();
    }
    if (!p) throw new Error('O painel não ligou. Rode `ptg painel` no terminal para ver o motivo.');
    return p;
  }

  async function agir(acao) {
    const doc = vscode.window.activeTextEditor?.document;
    if (!eh(doc)) throw new Error('Abra um arquivo .ptg primeiro.');
    await vscode.workspace.saveAll(false);
    const p = await painel(acao !== 'desligar');
    if (!p) return {};
    const projeto = raizDe(doc.fileName);
    const raiz = vscode.workspace.getWorkspaceFolder(doc.uri)?.uri.fsPath ?? projeto;
    const r = await fetch(`${p.base}/api/acao`, { method: 'POST', headers: { 'x-ptg-chave': p.chave }, body: JSON.stringify({ projeto, raiz, acao }) });
    const resposta = await r.json();
    if (!r.ok) throw new Error(resposta.erro);
    return resposta;
  }

  const registrar = (id, titulo, acao) =>
    vscode.commands.registerCommand(id, () =>
      vscode.window.withProgress({ location: vscode.ProgressLocation.Window, title: titulo }, async () => {
        if (!vscode.workspace.isTrusted) return vscode.window.showWarningMessage('Confie nesta pasta para usar os botões do Português.');
        try { return await acao(); } catch (e) { return void vscode.window.showErrorMessage(e.message); }
      }));

  const avisar = async (texto, botao, url) => { if (await vscode.window.showInformationMessage(texto, botao)) vscode.env.openExternal(vscode.Uri.parse(url)); };

  contexto.subscriptions.push(erros, barra, parar,
    vscode.window.onDidChangeActiveTextEditor(mostrar),
    vscode.workspace.onDidSaveTextDocument((doc) => { if (eh(doc) && vscode.workspace.isTrusted) gerar(raizDe(doc.fileName)); }),
    registrar('ptg.compilar', 'Compilando…', async () => {
      const { url } = await agir('compilar');
      avisar(`Ligado em ${url}`, 'Abrir página', url);
      return url;
    }),
    registrar('ptg.desligar', 'Desligando…', async () => {
      await agir('desligar');
      vscode.window.showInformationMessage('Projeto desligado.');
    }),
    registrar('ptg.painel', 'Abrindo o painel…', async () => vscode.env.openExternal(vscode.Uri.parse((await painel(true)).base))),
    registrar('ptg.executar', 'Executando…', async () => {
      const doc = vscode.window.activeTextEditor?.document;
      if (!eh(doc)) throw new Error('Abra um arquivo .ptg primeiro.');
      await doc.save();
      const ptg = vscode.workspace.getConfiguration('ptg').get('executavel') || 'ptg';
      const nome = { value: path.basename(doc.fileName), quoting: vscode.ShellQuoting.Strong };
      const tarefa = new vscode.Task({ type: 'ptg' }, vscode.TaskScope.Workspace, 'Executar', 'Português',
        new vscode.ShellExecution(ptg, ['executar', nome], { cwd: path.dirname(doc.fileName) }));
      tarefa.presentationOptions = { clear: true, focus: true, panel: vscode.TaskPanelKind.Shared };
      await vscode.tasks.executeTask(tarefa);
    }));
}

module.exports = { activate };
