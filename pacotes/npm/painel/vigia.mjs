// Vigia de um projeto: saúde, alertas, histórico de ações, cópia diária e páginas do site.
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import * as banco from "./banco.mjs";
import { gravar } from "./oficina.mjs";

const lerJson = (arquivo, padrao) => { try { return JSON.parse(readFileSync(arquivo, "utf8")); } catch { return padrao; } };
const inteiro = (n, min, max, texto) => {
  if (!Number.isInteger(n) || n < min || n > max) throw new Error(`${texto} vai de ${min} a ${max}.`);
  return n;
};
/** Um caminho deste site: começa com uma barra só. */
const caminhoCerto = (c) => typeof c === "string" && c.length <= 500 && /^\/(?![/\\])[^\s\\]*$/.test(c);

// ---- Ajustes: dados/vigia.json

const PADRAO = { ativa: true, caminho: "/", segundos: 30, religar: false, falhas: 10, lento: 1000, copiaDiaria: false };
const arquivoDosAjustes = (p) => join(p.saida, "dados", "vigia.json");
export const ajustes = (p) => ({ ...PADRAO, ...lerJson(arquivoDosAjustes(p), {}) });
export function mudarAjustes(p, novos) {
  if (!p.gerado) throw new Error("Compile o projeto uma vez antes de mudar isto.");
  const a = { ...ajustes(p), ...Object.fromEntries(Object.entries(novos ?? {}).filter(([k]) => Object.hasOwn(PADRAO, k))) };
  if (!caminhoCerto(a.caminho)) throw new Error("O endereço precisa começar com uma barra, como /ola.");
  inteiro(a.segundos, 5, 3600, "O intervalo");
  inteiro(a.falhas, 1, 100, "A porcentagem de erros");
  inteiro(a.lento, 50, 60_000, "O tempo");
  for (const k of ["ativa", "religar", "copiaDiaria"]) a[k] = a[k] === true;
  gravar(arquivoDosAjustes(p), JSON.stringify(a, null, 2));
}

// ---- Histórico de ações: dados/atividade.json

const arquivoDaAtividade = (p) => join(p.saida, "dados", "atividade.json");
export const atividade = (p) => lerJson(arquivoDaAtividade(p), []);
export function anotar(p, texto, tipo = "acao") {
  if (!existsSync(p.saida)) return;
  gravar(arquivoDaAtividade(p), JSON.stringify([{ quando: Date.now(), tipo, texto: String(texto).slice(0, 300) }, ...atividade(p)].slice(0, 500)));
}
/** O que a pessoa fez, em uma frase. Valores e senhas nunca entram. `null`: não vale anotar. */
export function frase(acao, d) {
  const nomes = {
    compilar: "Compilou e ligou", docker: "Ligou com Docker", desligar: "Desligou", pacotes: "Instalou pacotes do npm", configurar: "Mudou as configurações",
    versao: "Voltou o código para outra versão", site: "Mudou as páginas do site", ia: "Mudou a IA", vigia: "Mudou o vigia",
  };
  if (nomes[acao]) return nomes[acao];
  if (acao === "arquivo") return `${{ salvar: "Salvou", criar: "Criou", renomear: "Renomeou", apagar: "Apagou" }[d.operacao]} ${d.nome}${d.novo ? ` para ${d.novo}` : ""}`;
  if (acao === "dados") return { importar: `Trouxe a tabela ${d.nome}`, programa: `Criou o programa ${d.novo}`, exemplo: "Criou um exemplo em Python ou R" }[d.operacao];
  if (acao === "variavel") return d.operacao === "importar" ? "Colou várias variáveis" : `${d.operacao === "apagar" ? "Apagou" : "Salvou"} a variável ${d.nome}`;
  if (acao === "agenda") return { criar: `Criou a tarefa ${d.tarefa?.nome}`, apagar: "Apagou uma tarefa", pausar: "Pausou uma tarefa", ligar: "Continuou uma tarefa" }[d.operacao];
  if (acao !== "banco") return null;
  if (d.operacao === "sql") return d.escrever ? "Mudou o banco com SQL" : null;
  const onde = d.tabela ?? d.nome;
  return {
    mudar: `Mudou uma linha de ${onde}`, criar: `Criou uma linha em ${onde}`, apagar: `Apagou uma linha de ${onde}`, importar: `Importou linhas para ${onde}`,
    "criar-tabela": `Criou a tabela ${onde}`, "criar-coluna": `Criou uma coluna em ${onde}`, "renomear-coluna": `Renomeou uma coluna de ${onde}`, "apagar-coluna": `Apagou a coluna ${d.coluna} de ${onde}`,
    "renomear-tabela": `Renomeou a tabela ${onde} para ${d.nome}`, "apagar-tabela": `Apagou a tabela ${onde}`, "criar-indice": `Criou um índice em ${onde}`, copiar: "Fez uma cópia do banco", restaurar: "Voltou o banco para uma cópia",
  }[d.operacao] ?? null;
}

// ---- Saúde e alertas

const HISTORICO = 120;
/** Pede uma página ao projeto. O projeto não conta este pedido nos gráficos. */
async function conferir(porta, caminho) {
  const inicio = performance.now();
  try {
    const r = await fetch(`http://127.0.0.1:${porta}${caminho}`, { headers: { "x-ptg-vigia": "1" }, redirect: "manual", signal: AbortSignal.timeout(10_000) });
    await r.arrayBuffer();
    return { quando: Date.now(), certo: r.status < 400, codigo: r.status, ms: Math.round(performance.now() - inicio) };
  } catch (e) {
    return { quando: Date.now(), certo: false, codigo: null, ms: Math.round(performance.now() - inicio), texto: e.name === "TimeoutError" ? "Demorou mais de 10 segundos" : "Não respondeu" };
  }
}

/** Olha um projeto. `religar` é chamado quando ele cai, no máximo 3 vezes em 10 minutos. */
export async function vigiar(p, v, porta, religar) {
  const a = ajustes(p);
  v.saude ??= [];
  v.alertas ??= new Map();
  const alerta = (id, aberto, texto) => {
    if (aberto === v.alertas.has(id)) return;
    if (aberto) v.alertas.set(id, { id, texto, desde: Date.now() });
    else v.alertas.delete(id);
    anotar(p, aberto ? `Alerta: ${texto}` : `Resolvido: ${ALERTAS[id]}`, aberto ? "alerta" : "resolvido");
  };
  if (!a.ativa) return void v.alertas.clear();
  if (v.estado === "ligando") return;
  if (porta && Date.now() - (v.saude.at(-1)?.quando ?? 0) >= a.segundos * 1000) {
    const r = await conferir(porta, a.caminho);
    // O projeto pode ter sido desligado ou trocado enquanto a página era pedida.
    if (v.estado !== "ligado" || v.porta !== porta) return;
    v.saude = [...v.saude, r].slice(-HISTORICO);
  }
  const ultimas = v.saude.filter((s) => s.quando >= (v.desde ?? 0)).slice(-3);
  const semResposta = Boolean(porta) && ultimas.length === 3 && ultimas.every((s) => !s.certo);
  alerta("caiu", Boolean(v.caiu) || semResposta, v.caiu ? "O projeto parou sozinho" : `${a.caminho} falhou 3 vezes seguidas`);
  const minuto = Math.floor(Date.now() / 60_000);
  const recentes = v.registros.filter((r) => r.tipo === "pedido" && r.quando > Date.now() - 5 * 60_000);
  const ruins = recentes.filter((r) => r.codigo >= 400).length;
  alerta("falhas", recentes.length >= 10 && (ruins / recentes.length) * 100 >= a.falhas, `${a.falhas}% ou mais dos pedidos falharam em 5 minutos`);
  const tempos = recentes.map((r) => r.ms).sort((x, y) => x - y);
  alerta("lento", tempos.length >= 10 && tempos[Math.ceil(tempos.length * 0.75) - 1] >= a.lento, `Um em cada quatro pedidos demora ${a.lento} ms ou mais`);
  if (a.religar && (v.caiu || semResposta)) {
    v.religadas = (v.religadas ?? []).filter((m) => m > minuto - 10);
    if (v.religadas.length >= 3) return;
    v.religadas.push(minuto);
    anotar(p, "O vigia ligou o projeto de novo", "alerta");
    await religar();
  }
}
const ALERTAS = { caiu: "o projeto voltou a responder", falhas: "os pedidos pararam de falhar", lento: "os pedidos voltaram a ser rápidos" };

/** Uma cópia do banco por dia, quando a pessoa pede. */
export async function copiaDoDia(p) {
  if (!ajustes(p).copiaDiaria || !existsSync(join(p.saida, "dados"))) return;
  if (Date.now() - (banco.copias(p.saida)[0]?.quando ?? 0) < 86_400_000) return;
  if (!(await banco.esquema(p.saida)).tabelas.length) return;
  await banco.copiar(p.saida, "automatica");
  anotar(p, "Cópia diária do banco");
}

/** Quanto cada pasta gerada ocupa. */
export function espaco(p) {
  const medir = (caminho) => {
    const s = statSync(caminho, { throwIfNoEntry: false });
    if (!s?.isDirectory()) return s?.size ?? 0;
    return readdirSync(caminho).reduce((t, n) => t + medir(join(caminho, n)), 0);
  };
  if (!existsSync(p.saida)) return [];
  const itens = readdirSync(p.saida, { withFileTypes: true });
  const pastas = itens.filter((d) => d.isDirectory()).map((d) => ({ nome: d.name, tamanho: medir(join(p.saida, d.name)) }));
  return [...pastas, { nome: "arquivos soltos", tamanho: itens.filter((d) => d.isFile()).reduce((t, d) => t + medir(join(p.saida, d.name)), 0) }];
}

// ---- Site: dados/site.json. O servidor do projeto lê a cada pedido.

const arquivoDoSite = (p) => join(p.saida, "dados", "site.json");
export const site = (p) => ({ redirecionamentos: [], erro: { titulo: "", texto: "" }, manutencao: { ligada: false, texto: "" }, ...lerJson(arquivoDoSite(p), {}) });
const curto = (t, n) => String(t ?? "").trim().slice(0, n);

/** `operacao`: "redirecionar", "tirar" ou "paginas". */
export function mudarSite(p, d) {
  if (!p.gerado) throw new Error("Compile o projeto uma vez antes de mudar o site.");
  const s = site(p);
  if (d.operacao === "redirecionar") {
    const de = curto(d.de, 500).normalize("NFC");
    const para = curto(d.para, 2000);
    if (!caminhoCerto(de) || /[?#]/.test(de)) throw new Error("O endereço antigo precisa começar com uma barra, como /antigo.");
    if (/^\/(ptg|api|webhooks)(\/|$)/.test(de)) throw new Error("Este endereço é do próprio servidor.");
    if (!caminhoCerto(para) && !(/^https?:\/\//i.test(para) && URL.canParse(para))) throw new Error("O endereço novo precisa começar com uma barra ou com https://.");
    if (de === para) throw new Error("Os dois endereços são iguais.");
    s.redirecionamentos = [...s.redirecionamentos.filter((r) => r.de !== de), { de, para, permanente: d.permanente === true }].slice(-200);
  } else if (d.operacao === "tirar") s.redirecionamentos = s.redirecionamentos.filter((r) => r.de !== d.de);
  else if (d.operacao === "paginas") {
    s.erro = { titulo: curto(d.erro?.titulo, 100), texto: curto(d.erro?.texto, 1000) };
    s.manutencao = { ligada: d.manutencao?.ligada === true, texto: curto(d.manutencao?.texto, 1000) };
  } else throw new Error("Ação desconhecida.");
  gravar(arquivoDoSite(p), JSON.stringify(s, null, 2));
}
