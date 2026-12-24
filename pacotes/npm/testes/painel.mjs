// Testa o painel de ponta a ponta em uma pasta temporária.
// Precisa do programa em native/. Rode: node pacotes/npm/testes/painel.mjs
import assert from 'node:assert/strict';
import { spawn, spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createServer, request } from 'node:http';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { ajustes, atividade, mudarAjustes, vigiar } from '../painel/vigia.mjs';

const base = mkdtempSync(join(tmpdir(), 'ptg-painel-'));
const pasta = join(base, 'projetos');
const loja = join(pasta, 'Minha Loja');
const dados = join(base, 'dados');
mkdirSync(loja, { recursive: true });
writeFileSync(join(loja, 'portugues.toml'), '[projeto]\nnome = "Minha Loja"\n');
writeFileSync(join(loja, 'contas.api.ptg'), 'função somar(a b)\n    guarde("ultimo" a + b)\n    retorne a + b\n');

const PORTA = '4179';
const URL_PAINEL = `http://127.0.0.1:${PORTA}`;
const painel = spawn(process.execPath, [fileURLToPath(new URL('../painel/servidor.mjs', import.meta.url)), pasta, '--sem-abrir'], {
  env: { ...process.env, PTG_PAINEL_PORTA: PORTA, PTG_PAINEL_DADOS: dados },
  stdio: ['pipe', 'inherit', 'inherit'],
});

const ate = async (f, erro, ms = 20000) => {
  for (const fim = Date.now() + ms; Date.now() < fim; await new Promise((ok) => setTimeout(ok, 150))) {
    try { const v = await f(); if (v) return v; } catch { /* ainda não */ }
  }
  throw new Error(erro);
};

try {
  const chave = await ate(async () => (await fetch(`${URL_PAINEL}/ligado.js`)).ok
    && JSON.parse(readFileSync(join(dados, 'painel.json'), 'utf8')).chave, 'o painel não ligou');
  const pedir = async (rota, corpo, headers = { 'x-ptg-chave': chave }) => {
    const r = await fetch(URL_PAINEL + rota, { method: corpo ? 'POST' : 'GET', headers, body: corpo && JSON.stringify(corpo) });
    return { status: r.status, ...(await r.json()) };
  };
  const agir = (acao, mais) => pedir('/api/acao', { projeto: projeto.pasta, acao, ...mais });
  const chamar = (url, funcao, corpo) => fetch(`${url}/api/contas/${funcao}`, {
    method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(corpo),
  });

  // Só a própria página pode dar ordens.
  assert.equal((await pedir('/api/estado', null, {})).status, 403);
  assert.equal(await new Promise((ok) => request(URL_PAINEL, { headers: { host: 'mal.exemplo' } }, (r) => ok(r.resume().statusCode)).end()), 403);

  const projeto = await ate(async () => (await pedir('/api/estado')).projetos.find((p) => p.nome === 'Minha Loja'), 'o projeto não apareceu');
  assert.ok((await pedir('/api/acao', { projeto: tmpdir(), acao: 'desinstalar' })).status >= 400);

  const { url, erro } = await agir('compilar');
  assert.ok(url, erro);
  assert.equal((await (await chamar(url, 'somar', { a: 2, b: 3 })).json()).resultado, 5);

  // Salvar recompila e religa.
  writeFileSync(join(loja, 'contas.api.ptg'), 'função dobro(a)\n    retorne a * 2\n');
  await ate(async () => (await (await chamar(url, 'dobro', { a: 21 })).json()).resultado === 42, 'salvar não recompilou');

  // Banco: mudar um valor funciona; nome de coluna inventado é recusado.
  const banco = (mais) => agir('banco', { tabela: 'dados', operacao: 'mudar', id: 1, valor: '7', ...mais });
  assert.equal((await banco({ coluna: 'valor' })).status, 200);
  assert.ok((await banco({ coluna: 'valor" = 1; --' })).status >= 400);

  // Tabelas novas, ligação entre elas, busca e CSV.
  const de = `projeto=${encodeURIComponent(projeto.pasta)}`;
  const certo = async (mais) => assert.equal((await agir('banco', mais)).status, 200, JSON.stringify(mais));
  await certo({ operacao: 'criar-tabela', nome: 'clientes', colunas: [{ nome: 'nome', tipo: 'texto' }] });
  await certo({ operacao: 'criar-tabela', nome: 'vendas', colunas: [{ nome: 'cliente', liga: 'clientes' }] });
  await certo({ operacao: 'criar', tabela: 'clientes', valores: { nome: '=Ana' } });
  await certo({ operacao: 'criar', tabela: 'vendas', valores: { cliente: '1' } });
  assert.ok((await agir('banco', { operacao: 'criar', tabela: 'vendas', valores: { cliente: '9' } })).status >= 400);
  assert.ok((await agir('banco', { operacao: 'criar-tabela', nome: 'x"; --' })).status >= 400);
  assert.ok((await agir('banco', { operacao: 'apagar-tabela', tabela: 'dados' })).status >= 400);
  const esquema = await pedir(`/api/esquema?${de}`);
  assert.equal(esquema.tabelas.find((x) => x.nome === 'vendas').colunas[1].liga, 'clientes');
  assert.equal((await pedir(`/api/banco?${de}&tabela=clientes&busca=ana`)).total, 1);
  assert.equal((await pedir(`/api/banco?${de}&tabela=clientes&busca=%25`)).total, 0);
  assert.match((await pedir(`/api/csv?${de}&tabela=clientes`)).texto, /1;'=Ana/);

  // SQL: ler é direto; mudar pede confirmação e guarda uma cópia; ATTACH não passa.
  const sql = (comando, escrever) => agir('banco', { operacao: 'sql', sql: comando, escrever });
  assert.deepEqual((await sql('SELECT count(*) AS n FROM clientes')).linhas, [[1]]);
  assert.equal((await sql('DELETE FROM vendas')).confirmar, true);
  assert.equal((await pedir(`/api/copias?${de}`)).copias.length, 0);
  assert.equal((await sql('DELETE FROM vendas', true)).mudou, 1);
  assert.ok((await sql("/* x */ ATTACH 'fora.sqlite' AS f", true)).status >= 400);
  assert.ok((await sql('SELECT 1; DELETE FROM clientes')).status >= 400);

  // CSV: entra tudo ou nada. Um índice resolve o conselho da ligação.
  assert.ok((await agir('banco', { operacao: 'importar', tabela: 'vendas', colunas: ['cliente'], linhas: [['1'], ['99']] })).status >= 400);
  assert.equal((await pedir(`/api/banco?${de}&tabela=vendas`)).total, 0);
  await certo({ operacao: 'importar', tabela: 'clientes', colunas: ['nome'], linhas: [['Bia'], ['Caio']] });
  assert.equal((await pedir(`/api/banco?${de}&tabela=clientes`)).total, 3);
  const conselho = async (id) => (await pedir(`/api/conselhos?${de}`)).conselhos.some((c) => c.id === id);
  assert.ok(await conselho('indice-vendas-cliente'));
  await certo({ operacao: 'criar-indice', tabela: 'vendas', coluna: 'cliente' });
  assert.ok(!(await conselho('indice-vendas-cliente')));

  // Funções: a página testa a função do projeto ligado.
  const { funcoes } = await pedir(`/api/funcoes?${de}`);
  assert.deepEqual(funcoes.map((f) => [f.grupo, f.rota, f.parametros]), [['api', 'contas/dobro', ['a']]]);
  const testar = (rota, dados) => pedir('/api/chamar', { projeto: projeto.pasta, grupo: 'api', rota, dados });
  assert.equal(JSON.parse((await testar('contas/dobro', { a: 4 })).resposta).resultado, 8);
  assert.ok((await testar('../ptg/estado', {})).status >= 400);

  // Código: salvar compila; quem leu antes não apaga a mudança de outro; nada sai da pasta.
  const lido = await pedir(`/api/arquivo?${de}&nome=contas.api.ptg`);
  assert.equal((await agir('arquivo', { operacao: 'salvar', nome: lido.nome, marca: lido.marca, texto: 'função triplo(a)\n    retorne a * 3\n' })).status, 200);
  assert.equal(JSON.parse((await testar('contas/triplo', { a: 4 })).resposta).resultado, 12);
  assert.ok((await agir('arquivo', { operacao: 'salvar', nome: lido.nome, marca: lido.marca, texto: '' })).status >= 400);
  assert.ok((await agir('arquivo', { operacao: 'criar', nome: '../fora.ptg' })).status >= 400);
  assert.ok((await pedir(`/api/arquivo?${de}&nome=../fora.ptg`)).status >= 400);
  const lido2 = await pedir(`/api/arquivo?${de}&nome=contas.api.ptg`);
  const quebrado = await agir('arquivo', { operacao: 'salvar', nome: lido.nome, marca: lido2.marca, texto: 'se' });
  assert.ok(quebrado.erros.length > 0);
  assert.equal(quebrado.url, url, 'um erro no código não derruba o projeto');

  // Versões: voltar traz o código antigo de volta.
  const { versoes } = await pedir(`/api/versoes?${de}`);
  assert.ok(versoes.length >= 3);
  assert.equal((await agir('versao', { versao: versoes[1].nome })).status, 200);
  assert.equal(readFileSync(join(loja, 'contas.api.ptg'), 'utf8'), lido.texto);
  assert.ok((await agir('versao', { versao: '../../x.json' })).status >= 400);

  // Variáveis: uma senha nunca volta para a página; colar várias salva todas ou nenhuma.
  const variavel = (mais) => agir('variavel', mais);
  assert.equal((await variavel({ operacao: 'importar', texto: 'VAZIA=\nLOJA="Rua 1 # fundos"\nMINHA_SENHA=abc # nota' })).status, 200);
  assert.ok((await variavel({ operacao: 'importar', texto: 'NOVA=1\nPORTA=1' })).status >= 400);
  const { variaveis } = await pedir(`/api/variaveis?${de}`);
  const valorDe = (nome) => variaveis.find((x) => x.nome === nome);
  assert.equal(valorDe('VAZIA').vazia, true);
  assert.equal(valorDe('LOJA').valor, 'Rua 1 # fundos');
  assert.equal(valorDe('MINHA_SENHA').valor, null);
  assert.equal(valorDe('NOVA'), undefined);

  // Agenda: rodar agora anota o resultado.
  assert.equal((await agir('agenda', { operacao: 'criar', tarefa: { nome: 'Dobrar', grupo: 'api', rota: 'contas/dobro', dados: { a: 1 }, quando: { tipo: 'dia', hora: '03:00' } } })).status, 200);
  const [tarefa] = (await pedir(`/api/agenda?${de}`)).tarefas;
  assert.ok(tarefa.proxima > Date.now());
  assert.equal((await pedir('/api/tarefa', { projeto: projeto.pasta, id: tarefa.id })).certo, true);
  assert.equal((await pedir(`/api/agenda?${de}`)).tarefas[0].vezes.length, 1);

  // Site: redirecionar, página de erro e manutenção valem sem compilar.
  const abrirPagina = (caminho, headers = { accept: 'text/html' }) => fetch(url + caminho, { headers, redirect: 'manual' });
  const site = async (mais) => assert.equal((await agir('site', mais)).status, 200, JSON.stringify(mais));
  await site({ operacao: 'redirecionar', de: '/promoção', para: '/início?a=1&b=%20', permanente: true });
  const levado = await abrirPagina('/promo%C3%A7%C3%A3o');
  assert.equal(levado.status, 301);
  assert.equal(levado.headers.get('location'), '/in%C3%ADcio?a=1&b=%20');
  assert.equal((await fetch(`${url}/promoção`, { method: 'POST', redirect: 'manual' })).status, 308, 'um POST continua POST');
  for (const ruim of [{ de: '/a', para: '//mal.exemplo' }, { de: '/a', para: 'javascript:alert(1)' }, { de: '/a', para: '/\\mal.exemplo' }, { de: '/ptg/estado', para: '/' }]) {
    assert.ok((await agir('site', { operacao: 'redirecionar', ...ruim })).status >= 400, JSON.stringify(ruim));
  }
  await site({ operacao: 'paginas', erro: { titulo: 'Sumiu <b>', texto: '' } });
  const sumiu = await abrirPagina('/nada');
  assert.equal(sumiu.status, 404);
  assert.match(await sumiu.text(), /Sumiu &#60;b&#62;/);
  assert.equal((await (await abrirPagina('/nada', { accept: 'application/json' })).json()).erro, 'Página não encontrada.');
  await site({ operacao: 'paginas', manutencao: { ligada: true, texto: 'Já volta' } });
  assert.equal((await abrirPagina('/')).status, 503);
  assert.equal((await testar('contas/dobro', { a: 1 })).codigo, 503);
  assert.equal((await fetch(`${url}/ptg/estado`)).status, 200, 'o painel ainda conversa com o projeto');
  await site({ operacao: 'paginas', manutencao: { ligada: false } });
  assert.equal((await testar('contas/dobro', { a: 1 })).codigo, 200);

  // Vigia: confere o projeto sem contar como pedido; endereço de fora é recusado.
  assert.ok((await agir('vigia', { ajustes: { caminho: '//mal.exemplo' } })).status >= 400);
  assert.equal((await agir('vigia', { ajustes: { segundos: 5, copiaDiaria: true } })).status, 200);
  assert.equal(ajustes(projeto).copiaDiaria, true);
  const { saude, alertas } = await ate(async () => { const s = await pedir(`/api/saude?${de}`); return s.saude.length && s; }, 'o vigia não conferiu');
  assert.equal(saude.at(-1).certo, true);
  // Os erros de propósito acima podem abrir o alerta `falhas`, conforme a hora da conferência.
  assert.deepEqual(alertas.filter((x) => x.id !== 'falhas'), []);
  assert.ok((await pedir(`/api/espaco?${de}`)).pastas.some((x) => x.nome === 'dados' && x.tamanho > 0));

  // Histórico: diz o que foi feito e nunca mostra valores.
  const historico = JSON.stringify((await pedir(`/api/atividade?${de}`)).atividade);
  for (const parte of ['Compilou e ligou', 'Salvou contas.api.ptg', 'Criou a tabela clientes', 'Mudou o banco com SQL']) assert.ok(historico.includes(parte), parte);
  for (const valor of ['Rua 1', 'abc', '=Ana']) assert.ok(!historico.includes(valor), valor);

  // Projeto que cai: abre um alerta e tenta ligar no máximo 3 vezes.
  const feito = { ...projeto, gerado: true };
  mudarAjustes(feito, { religar: true });
  const caido = { estado: 'erro', caiu: true, registros: [] };
  let tentativas = 0;
  for (let i = 0; i < 5; i++) await vigiar(projeto, caido, null, async () => { tentativas += 1; });
  assert.equal(tentativas, 3);
  assert.ok(caido.alertas.has('caiu'));
  await vigiar(projeto, Object.assign(caido, { estado: 'ligado', caiu: false }), null, () => {});
  assert.equal(caido.alertas.size, 0);
  assert.equal(atividade(projeto)[0].tipo, 'resolvido');
  mudarAjustes(feito, { religar: false });

  // IA: a chave não volta para a página e não vai para outro serviço.
  const ia = async () => { const { status, ...v } = await pedir(`/api/ia?${de}`); return v; };
  const envDoProjeto = () => readFileSync(join(loja, 'output', 'minha-loja', '.env'), 'utf8');
  assert.equal((await agir('ia', { servico: 'openrouter', modelo: 'a/b', chave: 'segredo-1' })).status, 200);
  assert.deepEqual(await ia(), { servico: 'openrouter', modelo: 'a/b', endereco: '', temChave: true });
  assert.equal((await agir('ia', { servico: 'openrouter', modelo: 'a/c' })).status, 200);
  assert.match(envDoProjeto(), /IA_CHAVE=segredo-1/);
  assert.ok((await agir('ia', { servico: 'inventado' })).status >= 400);
  assert.ok((await agir('ia', { servico: 'outro' })).status >= 400);
  const falsa = createServer((req, res) => {
    assert.equal(req.headers.authorization, undefined);
    res.setHeader('content-type', 'application/json').end(JSON.stringify(req.url.endsWith('/models') ? { data: [{ id: 'm' }] } : { choices: [{ message: { content: 'funcionou' } }] }));
  });
  await new Promise((ok) => falsa.listen(0, '127.0.0.1', ok));
  assert.equal((await agir('ia', { servico: '', endereco: `http://127.0.0.1:${falsa.address().port}/v1` })).status, 200);
  assert.ok(!envDoProjeto().includes('segredo-1'));
  assert.equal((await agir('testar-ia')).resposta, 'funcionou');
  falsa.close();
  falsa.closeAllConnections();

  // Dados e treino: enviar, tratar, treinar, prever e guardar. O arquivo enviado não muda.
  const mandar = (mais) => agir('dados', mais);
  const flores = Array.from({ length: 40 }, (_, i) => `${i % 2 ? 'rosa' : ' lírio '};${i % 2 ? '9,5' : '2,1'};${i}`);
  const enviada = await mandar({ operacao: 'importar', nome: '../Flores do campo.csv', texto: `tipo;altura;id\n${flores.join('\n')}\n;;\n` });
  assert.equal(enviada.nome, 'Flores-do-campo.csv', enviada.erro);
  const enviado = readFileSync(join(loja, enviada.nome), 'utf8');
  assert.deepEqual((await pedir(`/api/tabelas-csv?${de}`)).tabelas.map((t) => t.nome), [enviada.nome]);
  const contar = (mais) => pedir('/api/dados', { projeto: projeto.pasta, nome: enviada.nome, ...mais });
  const passos = [['trate'], ['filtre', 'id >= 2'], ['ordene', 'id', 'decrescente']];
  const calculado = await contar({ passos, colunas: ['altura', 'tipo'], linha: [9] });
  assert.equal(calculado.total, 38, calculado.erro);
  assert.deepEqual(calculado.linhas[0], ['rosa', 9.5, 39]);
  assert.deepEqual(calculado.modelo, { linhas: 38, classes: 2, acerto: 100, previsao: 'rosa' });
  assert.match((await contar({ passos: [['filtre', 'peso > 2']] })).erro, /Passo 1, filtre: .*peso/);
  assert.ok((await contar({ passos: [['rode', 'x.py']] })).status >= 400);
  assert.ok((await contar({ nome: '../painel.json' })).status >= 400);
  assert.ok((await mandar({ operacao: 'importar', origem: 'file:///etc/passwd' })).status >= 400);
  const criado = await mandar({ operacao: 'programa', novo: 'treino', nome: enviada.nome, passos, colunas: ['altura', 'tipo'], linha: [9] });
  assert.equal(criado.nome, 'treino.ptg', criado.erro);
  assert.equal(readFileSync(join(loja, 'treino.ptg'), 'utf8'), calculado.codigo);
  assert.ok((await mandar({ operacao: 'programa', novo: 'treino', nome: enviada.nome, passos })).status >= 400);
  assert.equal(readFileSync(join(loja, enviada.nome), 'utf8'), enviado);
  const rodado = spawnSync(process.execPath, [fileURLToPath(new URL('../bin/ptg.cjs', import.meta.url)), 'executar', join(loja, 'treino.ptg')], { encoding: 'utf8' });
  assert.match(rodado.stdout, /altura[^]*\n100\r?\nrosa/, rodado.stderr);

  // Voltar uma cópia só com o projeto desligado.
  const { nome: copia } = (await pedir(`/api/copias?${de}`)).copias.at(-1);
  assert.ok((await agir('banco', { operacao: 'restaurar', copia })).status >= 400);

  // Gráficos: cada pedido ao projeto é contado, com os erros separados.
  await fetch(`${url}/nao-existe`);
  const contado = await ate(async () => {
    const p = (await pedir('/api/estado')).projetos.find((x) => x.nome === 'Minha Loja');
    return p.minutos.some((m) => m.erros > 0) && p;
  }, 'o pedido não foi contado');
  assert.ok(contado.pedidos >= 1);
  assert.ok((await pedir('/api/estado')).amostras.length > 0);
  assert.ok((await pedir(`/api/registros?${de}`)).linhas.some((r) => r.tipo === 'pedido' && r.codigo === 404 && r.caminho === '/nao-existe'));

  await pedir('/api/desligar-tudo', {});
  await ate(() => fetch(url).then(() => false, () => true), 'o projeto continuou ligado');
  await certo({ operacao: 'restaurar', copia });
  assert.equal((await pedir(`/api/banco?${de}&tabela=vendas`)).total, 1);
  assert.ok(existsSync(join(loja, 'output', 'minha-loja', 'README.md')));
  await pedir('/api/fechar', {});
  await ate(() => painel.exitCode === 0, 'o painel não fechou');
  console.log('Painel: tudo certo.');
} finally {
  painel.kill();
  rmSync(base, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
}
