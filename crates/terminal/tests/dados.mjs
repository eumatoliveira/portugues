// Testa dados e estatística com arquivos, Python e R.
// Python e R são opcionais: sem eles, só essa parte do teste é pulada.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, join } from "node:path";

const ptg = process.argv[2];
const pasta = mkdtempSync(join(tmpdir(), "ptg-dados-"));
const gravar = (nome, texto, opcoes) => writeFileSync(join(pasta, nome), texto, opcoes);
const rodar = (codigo, env = {}) => {
  gravar("a.ptg", codigo);
  const r = spawnSync(ptg, ["executar", "a.ptg"], { cwd: pasta, encoding: "utf8", env: { ...process.env, ...env } });
  return { saida: r.stdout.replaceAll("\r\n", "\n").trimEnd(), erros: r.stderr.replaceAll("\r\n", "\n"), codigo: r.status };
};
const certo = (codigo, esperado, env) => {
  const r = rodar(codigo, env);
  assert.equal(r.saida, esperado, r.erros);
  assert.equal(r.codigo, 0, r.erros);
};
const falha = (codigo, ...partes) => {
  const r = rodar(codigo);
  assert.equal(r.codigo, 3, r.saida + r.erros);
  for (const p of partes) assert.match(r.erros, p);
};

try {
  gravar("vendas.csv", 'cidade;preço;qtd;Observação\nSão Paulo;"R$ 1.234,50";2;ok\n Rio  ;R$ 10,00;NA;"a;b"\n Rio  ;R$ 10,00;NA;"a;b"\n;;;\nNatal;R$ 5,50;4;-\n');
  certo('dados = trate abra "vendas.csv"\nmostre dados\nescreva calcule "soma" dados "PRECO"\n', `cidade    |  preço | qtd | Observação
----------|--------|-----|-----------
São Paulo | 1234.5 |   2 | ok
Rio       |     10 |     | a;b
Natal     |    5.5 |   4 |
3 linha(s) e 4 coluna(s).
1250`);
  certo('dados = trate abra "vendas.csv"\nescreva filtre dados "preço > 9,5"\nescreva filtre dados "cidade = Natal"\nescreva filtre dados "qtd ="\nexporte "limpo.csv" dados\nguarde "t" dados\nt = busque "t"\nescreva escolha t "cidade"\n',
    '[["São Paulo" 1234.5 2 "ok"] ["Rio" 10 "" "a;b"]]\n[["Natal" 5.5 4 ""]]\n[["Rio" 10 "" "a;b"]]\n["São Paulo" "Rio" "Natal"]');
  const achar = (p) => readdirSync(p, { withFileTypes: true, recursive: true }).find((f) => f.name === "limpo.csv");
  const csv = achar(pasta);
  assert.equal(readFileSync(join(csv.parentPath, csv.name), "utf8"), "\ufeffcidade,preço,qtd,Observação\r\nSão Paulo,1234.5,2,ok\r\nRio,10,,\"a;b\"\r\nNatal,5.5,4,\r\n");

  // Valores conferidos com o módulo statistics do Python e com a integral da distribuição t.
  gravar("notas.csv", "turma,nota\nA,7.1\nA,8.4\nA,6.9\nA,9.3\nB,5.5\nB,6.1\nB,7.7\nB,4.9\nB,\n");
  certo('language english\ndata = open "notas.csv"\nprint summarize data\nprint summarize data "turma"\n',
    '[["turma" "text" 0 2 "" "" "" "" "" "" ""] ["nota" "number" 1 8 6.9875 1.47496973335 4.9 5.95 7 7.875 9.3]]\n[["A" 4 7.925] ["B" 5 6.05]]');
  const r = rodar('idioma español\nd = abre "notas.csv"\npara fila en compara d "turma" "nota"\n    escribe fila\n');
  const t = Object.fromEntries(r.saida.split("\n").map((l) => l.match(/^\["(.*)" (.*)\]$/).slice(1)));
  for (const [nome, valor] of [["t", 2.26856476507], ["grados de libertad", 5.97753886542], ["valor p", 0.0639571882543]]) assert.ok(Math.abs(t[nome] - valor) < 1e-9, `${nome}: ${t[nome]}`);

  gravar("api.json", '{"pagina":1,"itens":[{"id":7,"dono":{"nome":"Ana"},"nota":null},{"id":8,"dono":{"nome":"Bia"},"tags":["x"]}]}');
  certo('mostre abra "api.json"\n', "id | dono.nome | nota | tags\n---|-----------|------|------\n 7 | Ana       |      |\n 8 | Bia       |      | [\"x\"]\n2 linha(s) e 4 coluna(s).");

  falha('d = abra "vendas.csv"\nescreva escolha d "valor"\n', /PTG-0523[^]*a\.ptg:2[^]*cidade, preço, qtd/);
  falha('d = abra "vendas.csv"\nescreva calcule "média" d "cidade"\n', /PTG-0523[^]*São Paulo/);
  falha('d = abra "vendas.csv"\nescreva filtre d "preço maior 3"\n', /PTG-0523/);
  falha('escreva junte [[1 2]] [[1 3] [1 4]] 0\n', /PTG-0523[^]*mais de uma vez/);
  falha('exporte "../x.csv" [[1]]\n', /PTG-0523[^]*\.csv/);
  falha('escreva rode "x.txt"\n', /PTG-0524/);
  falha('escreva rode "../x.py"\n', /PTG-0517|PTG-0516|PTG-05/);
  falha('escreva rode "falta.py"\n', /PTG-0524[^]*falta\.py/);

  // Um arquivo que o programa não cita não vai para a pasta gerada.
  gravar("senhas.json", "{}");
  certo('escreva 1\n', "1");
  const todos = readdirSync(pasta, { recursive: true }).map(String);
  assert.equal(todos.filter((n) => n.endsWith("senhas.json")).length, 1);

  const tem = (...comandos) => comandos.some((c) => spawnSync(c, ["--version"]).status === 0);
  if (tem("python3", "python")) {
    gravar("conta.py", `import os
def principal(dados, fator=1):
    print("do Python")
    assert "IA_CHAVE" not in os.environ
    linhas = dados.to_dict("records") if hasattr(dados, "to_dict") else dados
    return [{"turma": l["turma"], "dobro": None if l["nota"] is None or l["nota"] != l["nota"] else l["nota"] * fator} for l in linhas]
`);
    certo('n = abra "notas.csv"\nd = rode "conta.py" n 2\nescreva d[0]\nescreva d[8]\nescreva escolha d "turma"\n', 'do Python\n["A" 14.2]\n["B" ""]\n["A" "A" "A" "A" "B" "B" "B" "B" "B"]', { IA_CHAVE: "segredo" });
    gravar("tipos.py", 'import datetime\ndef principal(*v):\n    return [v[0], 2.5, True, None, "é", datetime.date(2026, 1, 2)]\n');
    certo('escreva rode "tipos.py" "oi"\n', '["oi" 2.5 verdadeiro "" "é" "2026-01-02"]');
    gravar("erro.py", "def principal():\n    x = 1\n    return x / 0\n");
    falha('escreva 1\nescreva rode "erro.py"\n', /PTG-0524[^]*a\.ptg:2[^]*erro\.py[^]*linha 3[^]*ZeroDivisionError/);
    gravar("falta.py", "import biblioteca_que_nao_existe\ndef principal(): pass\n");
    falha('escreva rode "falta.py"\n', /PTG-0524[^]*biblioteca_que_nao_existe[^]*pip install/);
    gravar("sem.py", "x = 1\n");
    falha('escreva rode "sem.py"\n', /PTG-0524[^]*principal/);
  } else console.log("Python: pulado");

  if (tem("Rscript")) {
    gravar("conta.R", 'principal <- function(dados, fator) {\n  cat("do R\\n")\n  stopifnot(Sys.getenv("IA_CHAVE") == "")\n  aggregate(nota ~ turma, data = dados, FUN = function(x) sum(x) * fator)\n}\n');
    certo('n = abra "notas.csv"\nescreva rode "conta.R" n 2\n', 'do R\n[["A" 63.4] ["B" 48.4]]', { IA_CHAVE: "segredo" });
    gravar("teste.r", "principal <- function(a, b) t.test(a, b)$p.value\n");
    certo('escreva rode "teste.r" [1 2 3] [1 2 3]\n', "1");
    gravar("texto.R", 'principal <- function(x) list(nome = "é", v = x)\n');
    certo('escreva rode "texto.R" "007"\n', '[["nome" "é"] ["v" "007"]]');
    gravar("erro.R", 'principal <- function() stop("ruim")\n');
    falha('escreva rode "erro.R"\n', /PTG-0524[^]*ruim/);
    gravar("falta.R", "library(biblioteca.que.nao.existe)\nprincipal <- function() 1\n");
    falha('escreva rode "falta.R"\n', /PTG-0524[^]*biblioteca\.que\.nao\.existe[^]*install\.packages/);
  } else {
    // O teste do GitHub precisa ter o R: lá, pular seria esconder um erro.
    assert.notEqual(process.env.PTG_TESTE_R, "sim", "Falta o R");
    console.log("R: pulado");
  }
} finally {
  rmSync(pasta, { recursive: true, force: true, maxRetries: 5, retryDelay: 100 });
}
