#!/usr/bin/env node
/**
 * Gera a gramática de cores e o package.json da extensão.
 * Edite as PALAVRAS e as CORES aqui e rode: node pacotes/vscode/gerar-extensao.cjs
 */
'use strict';
const fs = require('node:fs');
const path = require('node:path');

/** Palavras de cada idioma. Um teste Rust confere esta lista com o compilador. */
const PALAVRAS = {
  pt: {
    diretiva: ['idioma', 'portugu[eê]s'],
    declaracao: ['variável', 'constante'], funcao: 'função',
    controle: ['retorne', 'se', 'senão', 'enquanto', 'para', 'em', 'até', 'pare', 'continue'],
    logicos: ['e', 'ou', 'não'], booleanos: ['verdadeiro', 'falso'],
    repita: ['repita', 'vezes'], para: 'para', nativas: ['escreva', 'leia', 'número', 'texto', 'tamanho', 'adicione', 'título', 'botão', 'limpe', 'guarde', 'busque', 'abra', 'treine', 'preveja', 'acerto', 'agrupe', 'pergunte', 'encontre', 'trate', 'complete', 'filtre', 'escolha', 'inclua', 'ordene', 'junte', 'resuma', 'calcule', 'compare', 'mostre', 'exporte', 'rode'],
  },
  en: {
    diretiva: ['language', 'english'],
    declaracao: ['variable', 'constant'], funcao: 'function',
    controle: ['return', 'if', 'else', 'while', 'for', 'in', 'to', 'break', 'continue'],
    logicos: ['and', 'or', 'not'], booleanos: ['true', 'false'],
    repita: ['repeat', 'times'], para: 'for', nativas: ['print', 'read', 'number', 'text', 'length', 'add', 'title', 'button', 'clear', 'save', 'load', 'open', 'train', 'predict', 'accuracy', 'group', 'ask', 'find', 'clean', 'fill', 'filter', 'choose', 'include', 'sort', 'join', 'summarize', 'calculate', 'compare', 'show', 'export', 'run'],
  },
  es: {
    diretiva: ['idioma', 'espa[nñ]ol'],
    declaracao: ['variable', 'constante'], funcao: 'función',
    controle: ['retorna', 'si', 'sino', 'mientras', 'para', 'en', 'hasta', 'rompe', 'continúa'],
    logicos: ['y', 'o', 'no'], booleanos: ['verdadero', 'falso'],
    repita: ['repite', 'veces'], para: 'para', nativas: ['escribe', 'lee', 'número', 'texto', 'longitud', 'agrega', 'título', 'botón', 'limpia', 'guarda', 'busca', 'abre', 'entrena', 'predice', 'acierto', 'agrupa', 'pregunta', 'encuentra', 'trata', 'completa', 'filtra', 'elige', 'incluye', 'ordena', 'une', 'resume', 'calcula', 'compara', 'muestra', 'exporta', 'ejecuta'],
  },
};

/** Uma função por cor. [nome, escopos, escuro, claro, negrito] */
const CORES = [
  ['Palavras da linguagem', ['keyword.control', 'keyword.operator.logical', 'keyword.other.directive', 'storage.type.function', 'storage.type.variable', 'punctuation.section.interpolation'], '#FF9FD0', '#A3195B', true],
  ['Funções', ['entity.name.function'], '#7CC4FF', '#0B5394', false],
  ['Funções prontas', ['support.function'], '#5BE7E0', '#00615C', true],
  ['Nome criado aqui', ['variable.other.definition', 'variable.parameter'], '#FFD166', '#7A4B00', false],
  ['Textos', ['string.quoted.double'], '#FFB38A', '#9A3412', false],
  ['Números e lógicos', ['constant.numeric', 'constant.language', 'constant.character.escape'], '#C4B5FD', '#5B21B6', false],
  ['Nomes seus', ['variable.other.readwrite'], '#EAF0F6', '#1F2937', false],
  ['Sinais', ['keyword.operator', 'punctuation'], '#C3CCD8', '#475569', false],
  ['Comentários', ['comment'], '#A3AEBF', '#5A6472', false],
];

const ACENTOS = { a: 'aáàâã', e: 'eéê', i: 'ií', o: 'oóôõ', u: 'uúü', c: 'cç', n: 'nñ' };
const semAcento = (s) => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '');
const flexivel = (s) => semAcento(s).replace(/[aeioucn]/g, (l) => `[${ACENTOS[l]}]`);
const palavra = (lista) => `(?<![\\p{L}\\p{N}_])(?:${lista.map(flexivel).join('|')})(?![\\p{L}\\p{N}_])`;
const NOME = '[\\p{L}_][\\p{L}\\p{N}\\p{M}_]*';

function gramatica() {
  const repository = {
    comentarios: { patterns: [
      { name: 'comment.line.double-slash.ptg', match: '//.*$' },
      { name: 'comment.block.ptg', begin: '/\\*', end: '\\*/' },
    ] },
    numeros: { patterns: [{ name: 'constant.numeric.ptg', match: '(?<![\\p{L}\\p{N}_])\\d+(?:\\.\\d+)?(?![\\p{L}\\p{N}_])' }] },
    sinais: { patterns: [
      { name: 'keyword.operator.comparison.ptg', match: '==|!=|<=|>=|<|>' },
      { name: 'keyword.operator.ptg', match: '[-+*/%=]' },
      { name: 'punctuation.brackets.ptg', match: '[()\\[\\]]' },
    ] },
  };
  for (const [id, p] of Object.entries(PALAVRAS)) {
    // Uma função pode vir sem parênteses: `escreva "Olá"`, `x = dobro 4`.
    const reservadas = palavra([p.funcao, ...p.declaracao, ...p.controle, ...p.logicos, ...p.booleanos]);
    const outra = `(?!${reservadas})(?!${palavra(p.nativas)})`;
    const VALOR = `(?=[ \\t]+(?:["\\d\\[(]|-\\S|(?!${reservadas})[\\p{L}_]))`;
    const SO = '(?=[ \\t]*(?://.*)?$)';
    repository[id] = { patterns: [{ include: '#comentarios' }, { include: `#texto-${id}` }, { include: `#codigo-${id}` }] };
    repository[`texto-${id}`] = {
      name: 'string.quoted.double.ptg', begin: '"', end: '"|$',
      patterns: [
        { name: 'constant.character.escape.ptg', match: '\\\\[ntr"\\\\{]' },
        { name: 'meta.interpolation.ptg', contentName: 'meta.embedded.expression.ptg', begin: '\\{', end: '\\}|(?=$)',
          captures: { 0: { name: 'punctuation.section.interpolation.ptg' } },
          patterns: [{ include: `#codigo-${id}` }, { include: `#texto-${id}` }] },
      ],
    };
    repository[`codigo-${id}`] = { patterns: [
      { begin: `(${palavra([p.funcao])})\\s+(${NOME})\\s*(\\()`, end: '\\)|$',
        beginCaptures: { 1: { name: 'storage.type.function.ptg' }, 2: { name: 'entity.name.function.ptg' }, 3: { name: 'punctuation.brackets.ptg' } },
        endCaptures: { 0: { name: 'punctuation.brackets.ptg' } },
        patterns: [{ name: 'variable.parameter.ptg', match: NOME }] },
      { begin: `(${palavra([p.funcao])})\\s+(${NOME})`, end: '$|(?=//)',
        beginCaptures: { 1: { name: 'storage.type.function.ptg' }, 2: { name: 'entity.name.function.ptg' } },
        patterns: [{ name: 'variable.parameter.ptg', match: NOME }] },
      { match: `^\\s*(${palavra([p.repita[0]])})(?=[ \\t]+[^=\\s])(?:(.*?)[ \\t]+(${palavra([p.repita[1]])})${SO})?`,
        captures: { 1: { name: 'keyword.control.ptg' }, 2: { patterns: [{ include: `#codigo-${id}` }] }, 3: { name: 'keyword.control.ptg' } } },
      { match: `^\\s*(?!${reservadas})(${NOME})(?=[ \\t]*=(?!=))`, captures: { 1: { name: 'variable.other.definition.ptg' } } },
      { match: `^\\s*${outra}(${NOME})(?:${VALOR}|${SO})`, captures: { 1: { name: 'entity.name.function.ptg' } } },
      { match: `^\\s*(${palavra(p.nativas)})${SO}`, captures: { 1: { name: 'support.function.ptg' } } },
      { match: `(?<![=!<>])(=)[ \\t]+${outra}(${NOME})${VALOR}`, captures: { 1: { name: 'keyword.operator.ptg' }, 2: { name: 'entity.name.function.ptg' } } },
      { match: `(${palavra(p.declaracao)})\\s+(${NOME})`, captures: { 1: { name: 'storage.type.variable.ptg' }, 2: { name: 'variable.other.definition.ptg' } } },
      { match: `(${palavra([p.para])})\\s+(${NOME})`, captures: { 1: { name: 'keyword.control.ptg' }, 2: { name: 'variable.other.definition.ptg' } } },
      { name: 'storage.type.function.ptg', match: palavra([p.funcao]) },
      { name: 'storage.type.variable.ptg', match: palavra(p.declaracao) },
      { name: 'keyword.control.ptg', match: palavra(p.controle) },
      { name: 'keyword.operator.logical.ptg', match: palavra(p.logicos) },
      { name: 'constant.language.boolean.ptg', match: palavra(p.booleanos) },
      { name: 'support.function.ptg', match: `${palavra(p.nativas)}(?:(?=\\s*\\()|${VALOR})` },
      { name: 'entity.name.function.ptg', match: `${NOME}(?=\\s*\\()` },
      { include: '#numeros' },
      { name: 'variable.other.readwrite.ptg', match: NOME },
      { include: '#sinais' },
    ] };
  }
  // A linha de idioma escolhe as palavras do resto do arquivo. Sem ela, vale o português.
  const diretiva = (id) => ({
    begin: `^\\s*(${PALAVRAS[id].diretiva[0]})\\s+(${PALAVRAS[id].diretiva[1]})\\b`,
    beginCaptures: { 1: { name: 'keyword.other.directive.ptg' }, 2: { name: 'constant.language.ptg' } },
    end: '(?!)', patterns: [{ include: `#${id}` }],
  });
  return {
    $schema: 'https://raw.githubusercontent.com/martinring/tmlanguage/master/tmlanguage.json',
    name: 'Português', scopeName: 'source.ptg',
    patterns: [diretiva('pt'), diretiva('en'), diretiva('es'), { include: '#pt' }],
    repository,
  };
}

const regras = (coluna) => ({
  textMateRules: CORES.map((c) => ({
    name: c[0], scope: c[1].map((e) => `source.ptg ${e}`),
    settings: { foreground: c[coluna], fontStyle: c[4] ? 'bold' : '' },
  })),
});

const COMANDOS = [
  ['compilar', 'Compilar e ligar', 'play'],
  ['desligar', 'Desligar', 'debug-stop'],
  ['executar', 'Executar no terminal', 'terminal'],
  ['painel', 'Abrir painel', 'dashboard'],
];

function pacote() {
  const icone = './icones/brasil.png';
  return {
    name: 'portugues-lang-vscode', displayName: 'Português (.ptg)',
    description: 'Cores, ícone e edição da linguagem Português (.ptg) em português, inglês e espanhol',
    version: '0.7.0', publisher: 'portugues-lang', license: 'MIT OR Apache-2.0',
    engines: { vscode: '^1.85.0' }, categories: ['Programming Languages'], icon: 'icones/brasil.png',
    main: './extension.js', keywords: ['portugues', 'ptg', 'iniciantes', 'acessibilidade', 'multilingual'],
    capabilities: { untrustedWorkspaces: { supported: 'limited', description: 'Sem confiança na pasta, só as cores funcionam.', restrictedConfigurations: ['ptg.executavel'] } },
    contributes: {
      commands: COMANDOS.map(([id, title, icone]) => ({ command: `ptg.${id}`, title, category: 'Português', icon: `$(${icone})` })),
      menus: { 'editor/title': COMANDOS.map(([id], i) => ({ command: `ptg.${id}`, when: 'resourceLangId == ptg', group: `navigation@${i + 1}` })) },
      configuration: { title: 'Português', properties: {
        'ptg.executavel': { type: 'string', default: 'ptg', scope: 'machine', description: 'Comando do compilador. Mude só se `ptg` não for encontrado.' },
      } },
      languages: [{ id: 'ptg', aliases: ['Português', 'portugues'], extensions: ['.ptg'], configuration: './language-configuration.json', icon: { light: icone, dark: icone } }],
      grammars: [{ language: 'ptg', scopeName: 'source.ptg', path: './ptg.tmLanguage.json' }],
      configurationDefaults: {
        'editor.tokenColorCustomizations': {
          // Chaves próprias: um `textMateRules` nas configurações da pessoa não apaga estas cores.
          '[*]': regras(2),
          [['Light', 'light', 'Claro', 'Day', 'Dawn', 'Latte'].map((t) => `[*${t}*]`).join('')]: regras(3),
        },
        '[ptg]': { 'editor.tabSize': 4, 'editor.insertSpaces': true },
      },
    },
  };
}

module.exports = { CORES, PALAVRAS };
if (require.main === module) {
  const gravar = (nome, dado) => fs.writeFileSync(path.join(__dirname, nome), JSON.stringify(dado, null, 2) + '\n');
  gravar('ptg.tmLanguage.json', gramatica());
  gravar('package.json', pacote());
}
