"""Generates complete PT, EN, and ES PDF manuals for the Português language.

Uses self-contained HTML/CSS with print pagination rendered via headless
Microsoft Edge or Google Chrome (zero extra Python dependencies required).
"""

from __future__ import annotations

import html
import os
import shutil
import subprocess
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT_DIR = ROOT / "docs" / "manuais" / "pdf"
HTML_DIR = ROOT / "docs" / "manuais" / "html"

CSS = r"""
@page {
  size: A4;
  margin: 15mm 14mm 17mm 14mm;
  @bottom-left {
    content: "Português Programming Language — v0.3 / Spec v0.0.1";
    font-family: "Segoe UI", system-ui, sans-serif;
    font-size: 7.5pt;
    color: #64748b;
  }
  @bottom-right {
    content: counter(page) " / " counter(pages);
    font-family: "Segoe UI", system-ui, sans-serif;
    font-size: 7.5pt;
    color: #475569;
  }
}
@page :first {
  margin: 0;
  @bottom-left { content: none; }
  @bottom-right { content: none; }
}
* { box-sizing: border-box; }
html, body {
  margin: 0;
  padding: 0;
  font-family: "Segoe UI", "Inter", system-ui, -apple-system, sans-serif;
  font-size: 8.4pt;
  line-height: 1.42;
  color: #1e293b;
  background: #ffffff;
}
.cover {
  height: 297mm;
  padding: 28mm 22mm 22mm 22mm;
  background: linear-gradient(155deg, #0b192c 0%, #102a43 55%, #0f4c5c 100%);
  color: #f8fafc;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  page-break-after: always;
}
.cover-badge {
  display: inline-block;
  padding: 5px 12px;
  border: 1px solid rgba(56, 189, 248, 0.55);
  border-radius: 999px;
  font-size: 8.5pt;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: #7dd3fc;
  margin-bottom: 18mm;
}
.cover h1 {
  font-size: 40pt;
  line-height: 1.08;
  margin: 0 0 8mm 0;
  letter-spacing: -0.02em;
  color: #ffffff;
}
.cover .subtitle {
  font-size: 14pt;
  line-height: 1.45;
  color: #cbd5e1;
  max-width: 145mm;
  margin: 0 0 14mm 0;
}
.cover-code {
  background: rgba(15, 23, 42, 0.72);
  border: 1px solid rgba(148, 163, 184, 0.3);
  border-left: 4px solid #22c55e;
  border-radius: 8px;
  padding: 14px 18px;
  font-family: "Cascadia Code", "Consolas", ui-monospace, monospace;
  font-size: 9.2pt;
  line-height: 1.55;
  color: #e2e8f0;
  white-space: pre;
}
.cover-meta {
  border-top: 1px solid rgba(148, 163, 184, 0.35);
  padding-top: 6mm;
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 8mm;
  font-size: 8.5pt;
  color: #cbd5e1;
}
.cover-meta strong {
  display: block;
  color: #ffffff;
  font-size: 9.2pt;
  margin-top: 2px;
}
h1.section {
  font-size: 14.5pt;
  color: #0f172a;
  border-bottom: 2.5px solid #0f766e;
  padding-bottom: 3px;
  margin: 12px 0 8px 0;
  page-break-after: avoid;
}
h2 {
  font-size: 11.5pt;
  color: #0f4c5c;
  margin: 14px 0 6px 0;
  page-break-after: avoid;
}
h3 {
  font-size: 10pt;
  color: #1e293b;
  margin: 10px 0 4px 0;
  page-break-after: avoid;
}
p { margin: 0 0 7px 0; }
ul, ol { margin: 0 0 8px 0; padding-left: 18px; }
li { margin-bottom: 3px; }
.toc {
  columns: 1;
  list-style: none;
  padding: 0;
  margin: 0 0 10px 0;
}
.toc li {
  padding: 4px 0;
  border-bottom: 1px dotted #cbd5e1;
  display: flex;
  justify-content: space-between;
  font-size: 9.5pt;
}
.toc li span.num {
  color: #0f766e;
  font-weight: 700;
  min-width: 28px;
  display: inline-block;
}
.toc-box {
  background: #f8fafc;
  border: 1px solid #e2e8f0;
  border-radius: 8px;
  padding: 12px 16px;
}
.page-break { page-break-before: auto; margin-top: 16px; }
pre {
  background: #0f172a;
  color: #e2e8f0;
  padding: 9px 12px;
  border-radius: 6px;
  font-family: "Cascadia Code", "Consolas", ui-monospace, monospace;
  font-size: 7.7pt;
  line-height: 1.42;
  overflow-x: hidden;
  white-space: pre-wrap;
  word-break: break-word;
  margin: 6px 0 10px 0;
  page-break-inside: avoid;
}
code {
  font-family: "Cascadia Code", "Consolas", ui-monospace, monospace;
  font-size: 8.3pt;
  background: #f1f5f9;
  color: #0f172a;
  padding: 1px 4px;
  border-radius: 3px;
}
pre code { background: transparent; color: inherit; padding: 0; font-size: inherit; }
table {
  width: 100%;
  border-collapse: collapse;
  margin: 6px 0 10px 0;
  font-size: 7.9pt;
  page-break-inside: auto;
}
thead { display: table-header-group; }
tr { page-break-inside: avoid; }
th {
  background: #0f4c5c;
  color: #ffffff;
  text-align: left;
  padding: 5px 6px;
  font-weight: 600;
}
td {
  border-bottom: 1px solid #e2e8f0;
  padding: 3px 5px;
  vertical-align: top;
}
tbody tr:nth-child(even) td { background: #f8fafc; }
.callout {
  border-left: 4px solid #0f766e;
  background: #f0fdfa;
  padding: 8px 11px;
  border-radius: 0 6px 6px 0;
  margin: 8px 0;
  font-size: 8.6pt;
  page-break-inside: avoid;
}
.callout.warn {
  border-left-color: #d97706;
  background: #fffbeb;
}
.callout.info {
  border-left-color: #0284c7;
  background: #f0f9ff;
}
.callout strong { color: #0f172a; }
.grid-2 {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 10px;
  margin: 6px 0 8px 0;
}
.card {
  border: 1px solid #e2e8f0;
  border-radius: 6px;
  padding: 8px 10px;
  background: #f8fafc;
  page-break-inside: avoid;
}
.card h3 { margin: 0 0 4px 0; color: #0f4c5c; font-size: 9.2pt; }
.svg-wrap {
  border: 1px solid #e2e8f0;
  border-radius: 8px;
  padding: 8px;
  background: #f8fafc;
  margin: 8px 0 10px 0;
  page-break-inside: avoid;
}
.ok { color: #15803d; font-weight: 600; }
.recheck { color: #b45309; font-weight: 600; }
.unconf { color: #b91c1c; font-weight: 600; }
.small { font-size: 7.8pt; color: #475569; }
"""

PIPELINE_SVG = """
<div class="svg-wrap">
<svg viewBox="0 0 760 170" width="100%" xmlns="http://www.w3.org/2000/svg" font-family="Segoe UI, system-ui, sans-serif">
  <defs>
    <marker id="arr" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
      <path d="M 0 1 L 10 5 L 0 9 z" fill="#0f4c5c"/>
    </marker>
  </defs>
  <rect x="8" y="20" width="95" height="52" rx="7" fill="#e0f2fe" stroke="#0284c7" stroke-width="1.5"/>
  <text x="55" y="42" text-anchor="middle" font-size="10" font-weight="700" fill="#0c4a6e">arquivo.ptg</text>
  <text x="55" y="57" text-anchor="middle" font-size="8.5" fill="#0369a1">PT / EN / ES</text>

  <line x1="103" y1="46" x2="124" y2="46" stroke="#0f4c5c" stroke-width="1.5" marker-end="url(#arr)"/>

  <rect x="126" y="20" width="102" height="52" rx="7" fill="#f0fdfa" stroke="#0f766e" stroke-width="1.5"/>
  <text x="177" y="42" text-anchor="middle" font-size="10" font-weight="700" fill="#134e4a">lexico.rs</text>
  <text x="177" y="57" text-anchor="middle" font-size="8" fill="#0f766e">NFC · XID · UTS #39</text>

  <line x1="228" y1="46" x2="249" y2="46" stroke="#0f4c5c" stroke-width="1.5" marker-end="url(#arr)"/>

  <rect x="251" y="20" width="100" height="52" rx="7" fill="#f0fdfa" stroke="#0f766e" stroke-width="1.5"/>
  <text x="301" y="42" text-anchor="middle" font-size="10" font-weight="700" fill="#134e4a">sintaxe.rs</text>
  <text x="301" y="57" text-anchor="middle" font-size="8" fill="#0f766e">RD + Pratt · AST</text>

  <line x1="351" y1="46" x2="372" y2="46" stroke="#0f4c5c" stroke-width="1.5" marker-end="url(#arr)"/>

  <rect x="374" y="20" width="102" height="52" rx="7" fill="#f0fdfa" stroke="#0f766e" stroke-width="1.5"/>
  <text x="425" y="42" text-anchor="middle" font-size="10" font-weight="700" fill="#134e4a">semantica.rs</text>
  <text x="425" y="57" text-anchor="middle" font-size="8" fill="#0f766e">Scopes &amp; Types</text>

  <line x1="476" y1="46" x2="497" y2="46" stroke="#0f4c5c" stroke-width="1.5" marker-end="url(#arr)"/>

  <rect x="499" y="20" width="110" height="52" rx="7" fill="#dcfce7" stroke="#15803d" stroke-width="1.5"/>
  <text x="554" y="42" text-anchor="middle" font-size="10" font-weight="700" fill="#14532d">gerador_js.rs</text>
  <text x="554" y="57" text-anchor="middle" font-size="8" fill="#166534">.mjs + ECMA-426</text>

  <line x1="609" y1="46" x2="630" y2="46" stroke="#0f4c5c" stroke-width="1.5" marker-end="url(#arr)"/>

  <rect x="632" y="14" width="120" height="64" rx="7" fill="#fef3c7" stroke="#d97706" stroke-width="1.5"/>
  <text x="692" y="36" text-anchor="middle" font-size="9.5" font-weight="700" fill="#78350f">gerado/&lt;dest&gt;/</text>
  <text x="692" y="50" text-anchor="middle" font-size="8" fill="#92400e">backend: Node.js</text>
  <text x="692" y="63" text-anchor="middle" font-size="8" fill="#92400e">web: index.html</text>

  <!-- Secondary branches -->
  <line x1="177" y1="72" x2="177" y2="108" stroke="#64748b" stroke-width="1.2" stroke-dasharray="4 3" marker-end="url(#arr)"/>
  <rect x="108" y="110" width="138" height="44" rx="6" fill="#f1f5f9" stroke="#64748b" stroke-width="1.2"/>
  <text x="177" y="129" text-anchor="middle" font-size="9.2" font-weight="700" fill="#334155">traducao.rs</text>
  <text x="177" y="143" text-anchor="middle" font-size="7.8" fill="#475569">PT ↔ EN ↔ ES (byte spans)</text>

  <line x1="362" y1="72" x2="362" y2="108" stroke="#b91c1c" stroke-width="1.2" stroke-dasharray="4 3" marker-end="url(#arr)"/>
  <rect x="275" y="110" width="195" height="44" rx="6" fill="#fef2f2" stroke="#dc2626" stroke-width="1.2"/>
  <text x="372" y="129" text-anchor="middle" font-size="9.2" font-weight="700" fill="#7f1d1d">diagnostico.rs (PTG-XXXX)</text>
  <text x="372" y="143" text-anchor="middle" font-size="7.8" fill="#991b1b">Text (PT/EN/ES) &amp; LSP JSON</text>

  <line x1="554" y1="72" x2="554" y2="108" stroke="#0284c7" stroke-width="1.2" stroke-dasharray="4 3" marker-end="url(#arr)"/>
  <rect x="498" y="110" width="142" height="44" rx="6" fill="#eff6ff" stroke="#2563eb" stroke-width="1.2"/>
  <text x="569" y="129" text-anchor="middle" font-size="9.2" font-weight="700" fill="#1e3a8a">mapa_fonte.rs</text>
  <text x="569" y="143" text-anchor="middle" font-size="7.8" fill="#1d4ed8">Base64-VLQ Source Map v3</text>
</svg>
</div>
"""

EBNF = """programa       = [ diretiva_idioma ] { NEWLINE } { declaracao { separador } } EOF ;
diretiva_idioma = ( "idioma" ( "português" | "portugues" | "español" | "espanol" )
                  | "language" "english" ) NEWLINE ;
separador      = ";" | NEWLINE ;
declaracao     = funcao | instrucao ;
funcao         = FUNC IDENT "(" [ parametros ] ")" [ "->" tipo ] bloco ;
parametros     = parametro { "," parametro } [ "," ] ;
parametro      = IDENT ":" tipo ;
bloco          = "{" { separador } { instrucao { separador } } "}" ;
instrucao      = decl_var | retorno | BREAK | CONTINUE
               | condicional | enquanto | para | atribuicao_ou_expr ;
decl_var       = ( VAR | CONST ) IDENT [ ":" tipo ] "=" expr ;
retorno        = RETURN [ expr ] ;
condicional    = IF expr bloco { ELSE IF expr bloco } [ ELSE bloco ] ;
enquanto       = WHILE expr bloco ;
para           = FOR IDENT IN expr bloco ;
atribuicao_ou_expr = expr [ "=" expr ] ;
tipo           = IDENT [ "<" tipo ">" ] ;

(* Pratt expression precedence — lowest to highest *)
expr           = ou_logico ;
ou_logico      = e_logico { OR e_logico } ;             (* bp 1/2  *)
e_logico       = igualdade { AND igualdade } ;          (* bp 3/4  *)
igualdade      = comparacao { ("==" | "!=") comparacao } ; (* bp 5/6 *)
comparacao     = intervalo { ("<" | "<=" | ">" | ">=") intervalo } ; (* bp 7/8 *)
intervalo      = aditivo [ (".." | "..=") aditivo ] ;   (* bp 9/10 *)
aditivo        = multiplicativo { ("+" | "-") multiplicativo } ; (* bp 11/12 *)
multiplicativo = unario { ("*" | "/" | "%") unario } ;  (* bp 13/14 *)
unario         = ("-" | NOT) unario | posfixo ;         (* right bp 15 *)
posfixo        = primario { "(" [ argumentos ] ")" | "[" expr "]" } ; (* bp 17 *)
argumentos     = expr { "," expr } [ "," ] ;
primario       = INTEIRO | REAL | TEXTO_SIMPLES | TEXTO_INTERPOLADO
               | TRUE | FALSE | IDENT | "[" [ argumentos ] "]" | "(" expr ")" ;"""

MONARCH_SNIPPET = """// Monaco Editor + Monarch (https://microsoft.github.io/monaco-editor/monarch.html)
monaco.languages.register({ id: 'portugues', extensions: ['.ptg'] });

monaco.languages.setMonarchTokensProvider('portugues', {
  defaultToken: '',
  keywords: [
    // PT
    'função', 'funcao', 'variável', 'variavel', 'constante', 'retorne',
    'se', 'senão', 'senao', 'enquanto', 'para', 'em', 'pare', 'continue',
    'verdadeiro', 'falso', 'e', 'ou', 'não', 'nao',
    // EN
    'function', 'variable', 'constant', 'return', 'if', 'else', 'while',
    'for', 'in', 'break', 'true', 'false', 'and', 'or', 'not',
    // ES
    'función', 'funcion', 'retorna', 'si', 'sino', 'mientras', 'en',
    'rompe', 'continúa', 'continua', 'verdadero', 'y', 'o', 'no'
  ],
  typeKeywords: [
    'Inteiro', 'Integer', 'Entero', 'Real', 'Texto', 'Text',
    'Lógico', 'Logico', 'Boolean', 'Lista', 'List', 'Vazio', 'Void', 'Vacío', 'Vacio'
  ],
  tokenizer: {
    root: [
      [/^\\s*(idioma\\s+(portugu[eê]s|espa[nñ]ol)|language\\s+english)\\b/, 'metatag'],
      [/\\/\\/.*/, 'comment'],
      [/\\/\\*/, 'comment', '@comment'],
      [/"/, { token: 'string.quote', next: '@string' }],
      [/\\d+\\.\\d+/, 'number.float'],
      [/\\d+/, 'number'],
      [/\\.\\.=?|->|==|!=|<=|>=|[+\\-*/%=<>]/, 'operator'],
      [/[a-zA-Z_\\u00C0-\\u024F][\\w\\u00C0-\\u024F]*/, {
        cases: {
          '@keywords': 'keyword',
          '@typeKeywords': 'type',
          '@default': 'identifier'
        }
      }],
      [/[{}()\\[\\],:;]/, 'delimiter']
    ],
    comment: [
      [/[^/*]+/, 'comment'],
      [/\\*\\//, 'comment', '@pop'],
      [/[/*]/, 'comment']
    ],
    string: [
      [/[^\\\\"{]+/, 'string'],
      [/\\{/, { token: 'delimiter.bracket', next: '@interpolation' }],
      [/\\\\[ntr"\\\\{]/, 'string.escape'],
      [/\\\\./, 'string.escape.invalid'],
      [/"/, { token: 'string.quote', next: '@pop' }]
    ],
    interpolation: [
      [/[a-zA-Z_\\u00C0-\\u024F][\\w\\u00C0-\\u024F]*/, 'variable'],
      [/\\}/, { token: 'delimiter.bracket', next: '@pop' }]
    ]
  }
});"""


def keywords_table(col1: str, col2: str, col3: str, col4: str) -> str:
    rows = [
        ("Func", "função, funcao", "function", "función, funcion"),
        ("Var", "variável, variavel", "variable", "variable"),
        ("Const", "constante", "constant", "constante"),
        ("Return", "retorne", "return", "retorna"),
        ("If", "se", "if", "si"),
        ("Else", "senão, senao", "else", "sino"),
        ("While", "enquanto", "while", "mientras"),
        ("For", "para", "for", "para"),
        ("In", "em", "in", "en"),
        ("Break", "pare", "break", "rompe"),
        ("Continue", "continue", "continue", "continúa, continua"),
        ("True", "verdadeiro", "true", "verdadero"),
        ("False", "falso", "false", "falso"),
        ("And", "e", "and", "y"),
        ("Or", "ou", "or", "o"),
        ("Not", "não, nao", "not", "no"),
    ]
    body = "".join(
        f"<tr><td><code>{c}</code></td><td><code>{pt}</code></td><td><code>{en}</code></td><td><code>{es}</code></td></tr>"
        for c, pt, en, es in rows
    )
    return f"<table><thead><tr><th>{col1}</th><th>{col2}</th><th>{col3}</th><th>{col4}</th></tr></thead><tbody>{body}</tbody></table>"


def types_builtins_table(h_kind: str, h_pt: str, h_en: str, h_es: str) -> str:
    rows = [
        ("Type / Integer", "Inteiro", "Integer", "Entero"),
        ("Type / Real", "Real", "Real", "Real"),
        ("Type / Text", "Texto", "Text", "Texto"),
        ("Type / Boolean", "Lógico, Logico", "Boolean", "Lógico, Logico"),
        ("Type / List", "Lista&lt;T&gt;", "List&lt;T&gt;", "Lista&lt;T&gt;"),
        ("Type / Void", "Vazio", "Void", "Vacío, Vacio"),
        ("Builtin / print", "escreva(v)", "print(v)", "escribe(v)"),
        ("Builtin / length", "tamanho(x)", "length(x)", "longitud(x)"),
        ("Builtin / append", "adicione(l, v)", "add(l, v)", "agrega(l, v)"),
    ]
    body = "".join(
        f"<tr><td>{k}</td><td><code>{pt}</code></td><td><code>{en}</code></td><td><code>{es}</code></td></tr>"
        for k, pt, en, es in rows
    )
    return f"<table><thead><tr><th>{h_kind}</th><th>{h_pt}</th><th>{h_en}</th><th>{h_es}</th></tr></thead><tbody>{body}</tbody></table>"


def diag_table(lang: str) -> str:
    headers = {
        "pt": ("Código", "Severidade (LSP)", "Descrição"),
        "en": ("Code", "Severity (LSP)", "Description"),
        "es": ("Código", "Severidad (LSP)", "Descripción"),
    }[lang]
    sev_err = {"pt": "Erro (1)", "en": "Error (1)", "es": "Error (1)"}[lang]
    sev_warn = {"pt": "Aviso (2)", "en": "Warning (2)", "es": "Advertencia (2)"}[lang]
    data = [
        ("PTG-0001", sev_err, {
            "pt": "Caractere inválido ou inesperado no código.",
            "en": "Invalid or unexpected character in source code.",
            "es": "Carácter inválido o inesperado en el código.",
        }),
        ("PTG-0002", sev_err, {
            "pt": "Texto (\"...\") sem aspas de fechamento.",
            "en": "Unterminated text literal (\"...\").",
            "es": "Texto (\"...\") sin comillas de cierre.",
        }),
        ("PTG-0003", sev_err, {
            "pt": "Sequência de escape inválida (aceitas: \\n \\t \\r \\\" \\\\ \\{).",
            "en": "Invalid escape sequence (allowed: \\n \\t \\r \\\" \\\\ \\{).",
            "es": "Secuencia de escape inválida (permitidas: \\n \\t \\r \\\" \\\\ \\{).",
        }),
        ("PTG-0004", sev_err, {
            "pt": "Comentário de bloco /* sem fechamento */.",
            "en": "Unterminated block comment /* without */.",
            "es": "Comentario de bloque /* sin cierre */.",
        }),
        ("PTG-0005", sev_err, {
            "pt": "Número inválido ou Inteiro fora do limite seguro de 53 bits.",
            "en": "Invalid number or Integer exceeding safe 53-bit range.",
            "es": "Número inválido o Entero fuera del límite seguro de 53 bits.",
        }),
        ("PTG-0006", sev_err, {
            "pt": "Interpolação {...} inválida ou sem fechamento.",
            "en": "Invalid or unterminated {...} interpolation.",
            "es": "Interpolación {...} inválida o sin cierre.",
        }),
        ("PTG-0007", sev_warn, {
            "pt": "Identificador visualmente confundível com outro (UTS #39 skeleton).",
            "en": "Identifier visually confusable with another (UTS #39 skeleton).",
            "es": "Identificador visualmente confundible con otro (UTS #39 skeleton).",
        }),
        ("PTG-0008", sev_warn, {
            "pt": "Identificador mistura alfabetos Unicode diferentes (UTS #39).",
            "en": "Identifier mixes different Unicode scripts (UTS #39).",
            "es": "Identificador mezcla alfabetos Unicode distintos (UTS #39).",
        }),
        ("PTG-0009", sev_err, {
            "pt": "Diretiva de idioma desconhecida ou fora da primeira linha.",
            "en": "Unknown language directive or placed after code.",
            "es": "Directiva de idioma desconocida o fuera del inicio.",
        }),
        ("PTG-0101", sev_err, {
            "pt": "Token inesperado ou erro de sintaxe geral.",
            "en": "Unexpected token or general syntax error.",
            "es": "Token inesperado o error de sintaxis general.",
        }),
        ("PTG-0102", sev_err, {
            "pt": "Falta delimitador de fechamento (}, ) ou ]).",
            "en": "Missing closing delimiter (}, ) or ]).",
            "es": "Falta delimitador de cierre (}, ) o ]).",
        }),
        ("PTG-0103", sev_err, {
            "pt": "Falta um nome (identificador).",
            "en": "Missing name (identifier).",
            "es": "Falta un nombre (identificador).",
        }),
        ("PTG-0104", sev_err, {
            "pt": "Falta um tipo válido.",
            "en": "Missing valid type.",
            "es": "Falta un tipo válido.",
        }),
        ("PTG-0105", sev_err, {
            "pt": "Falta uma expressão.",
            "en": "Missing expression.",
            "es": "Falta una expresión.",
        }),
        ("PTG-0106", sev_err, {
            "pt": "pare/continue usado fora de um laço.",
            "en": "break/continue used outside a loop.",
            "es": "rompe/continúa usado fuera de un bucle.",
        }),
        ("PTG-0107", sev_err, {
            "pt": "retorne usado fora de uma função.",
            "en": "return used outside a function.",
            "es": "retorna usado fuera de una función.",
        }),
        ("PTG-0108", sev_err, {
            "pt": "Alvo de atribuição inválido (use variável ou lista[i]).",
            "en": "Invalid assignment target (use variable or list[i]).",
            "es": "Destino de asignación inválido (usa variable o lista[i]).",
        }),
        ("PTG-0201", sev_err, {
            "pt": "Tipos incompatíveis.",
            "en": "Incompatible types.",
            "es": "Tipos incompatibles.",
        }),
        ("PTG-0202", sev_err, {
            "pt": "Condição de se/enquanto precisa ser Lógico.",
            "en": "Condition for if/while must be Boolean.",
            "es": "La condición de si/mientras debe ser Lógico.",
        }),
        ("PTG-0203", sev_err, {
            "pt": "Operador incompatível com os tipos informados.",
            "en": "Operator incompatible with given types.",
            "es": "Operador incompatible con los tipos dados.",
        }),
        ("PTG-0204", sev_err, {
            "pt": "Quantidade incorreta de argumentos na chamada.",
            "en": "Wrong number of arguments in function call.",
            "es": "Cantidad incorrecta de argumentos en la llamada.",
        }),
        ("PTG-0205", sev_err, {
            "pt": "Tipo de retorno incompatível ou caminho sem retorne.",
            "en": "Incompatible return type or missing return path.",
            "es": "Tipo de retorno incompatible o camino sin retorna.",
        }),
        ("PTG-0206", sev_err, {
            "pt": "Valor não iterável no para (esperado intervalo ou Lista).",
            "en": "Non-iterable value in for loop (expected range or List).",
            "es": "Valor no iterable en para (esperado rango o Lista).",
        }),
        ("PTG-0207", sev_err, {
            "pt": "Valor não indexável ou índice não é Inteiro.",
            "en": "Value is not indexable or index is not Integer.",
            "es": "Valor no indexable o índice no es Entero.",
        }),
        ("PTG-0208", sev_err, {
            "pt": "Lista vazia exige anotação explícita (: Lista<Tipo>).",
            "en": "Empty list requires explicit annotation (: List<Type>).",
            "es": "Lista vacía requiere anotación explícita (: Lista<Tipo>).",
        }),
        ("PTG-0209", sev_err, {
            "pt": "Lista com tipos de elementos misturados.",
            "en": "List with mixed element types.",
            "es": "Lista con tipos de elementos mezclados.",
        }),
        ("PTG-0210", sev_err, {
            "pt": "Intervalo a..b exige dois limites Inteiro.",
            "en": "Range a..b requires two Integer bounds.",
            "es": "Rango a..b requiere dos límites Entero.",
        }),
        ("PTG-0211", sev_err, {
            "pt": "Expressão chamada não é uma função.",
            "en": "Called expression is not a function.",
            "es": "La expresión llamada no es una función.",
        }),
        ("PTG-0301", sev_err, {
            "pt": "Nome usado antes de ser declarado.",
            "en": "Name used before declaration.",
            "es": "Nombre usado antes de declararse.",
        }),
        ("PTG-0302", sev_err, {
            "pt": "Tentativa de alterar uma constante.",
            "en": "Attempt to reassign a constant.",
            "es": "Intento de modificar una constante.",
        }),
        ("PTG-0303", sev_err, {
            "pt": "Nome já declarado no mesmo escopo.",
            "en": "Name already declared in this scope.",
            "es": "Nombre ya declarado en este ámbito.",
        }),
        ("PTG-0304", sev_err, {
            "pt": "principal()/main() não pode ter parâmetros nem retorno.",
            "en": "main()/principal() cannot take parameters or return a value.",
            "es": "principal()/main() no puede tener parámetros ni retorno.",
        }),
        ("PTG-0401", sev_err, {
            "pt": "Colisão de identificador ao traduzir para outro idioma.",
            "en": "Identifier collision when translating to target language.",
            "es": "Colisión de identificador al traducir al idioma destino.",
        }),
        ("PTG-0402", sev_err, {
            "pt": "Erros léxicos impedem a tradução do arquivo.",
            "en": "Lexical errors prevent translating the file.",
            "es": "Los errores léxicos impiden traducir el archivo.",
        }),
        ("PTG-0901", sev_err, {
            "pt": "Node.js não encontrado no PATH.",
            "en": "Node.js not found on PATH.",
            "es": "Node.js no encontrado en el PATH.",
        }),
        ("PTG-0902", sev_err, {
            "pt": "Erro de leitura ou escrita em arquivo/pasta.",
            "en": "File or directory read/write error.",
            "es": "Error de lectura o escritura en archivo/carpeta.",
        }),
        ("PTG-0903", sev_err, {
            "pt": "Configuração portugues.toml inválida.",
            "en": "Invalid portugues.toml configuration.",
            "es": "Configuración portugues.toml inválida.",
        }),
        ("PTG-0904", sev_err, {
            "pt": "Argumento ou destino de CLI inválido.",
            "en": "Invalid CLI argument or destination.",
            "es": "Argumento o destino de CLI inválido.",
        }),
    ]
    body = "".join(
        f"<tr><td><code>{code}</code></td><td>{sev}</td><td>{html.escape(desc[lang])}</td></tr>"
        for code, sev, desc in data
    )
    return f"<table><thead><tr><th>{headers[0]}</th><th>{headers[1]}</th><th>{headers[2]}</th></tr></thead><tbody>{body}</tbody></table>"


def sources_table(lang: str) -> str:
    h = {
        "pt": ("Fato técnico", "Fonte oficial", "Status"),
        "en": ("Technical fact", "Official source", "Status"),
        "es": ("Dato técnico", "Fuente oficial", "Estado"),
    }[lang]
    ok = {"pt": "✅ verificado", "en": "✅ verified", "es": "✅ verificado"}[lang]
    rw = {"pt": "⚠️ reverificar", "en": "⚠️ re-verify", "es": "⚠️ reverificar"}[lang]
    no = {"pt": "❌ NÃO CONFIRMADO", "en": "❌ UNCONFIRMED", "es": "❌ NO CONFIRMADO"}[lang]
    rows = [
        ("UAX #31: XID_Start / XID_Continue (Unicode 18.0.0)", "unicode.org/reports/tr31/", "ok", ok),
        ("UTS #39: skeleton / MixedScript (18.0.0)", "unicode.org/reports/tr39/", "ok", ok),
        ("ECMA-262: ID_Start &amp; 38 ReservedWord (§12.7.2)", "tc39.es/ecma262/", "ok", ok),
        ("Node.js ESM: .mjs always ES module", "nodejs.org/api/esm.html", "ok", ok),
        ("ECMA-426: Source Map v3 &amp; sourceMappingURL", "tc39.es/ecma426/", "ok", ok),
        ("Crates: unicode-ident 1.0.27, unicode-normalization 0.1.26, unicode-security 0.1.3", "crates.io / docs.rs", "ok", ok),
        ("Monaco Editor (MIT) &amp; Monarch setMonarchTokensProvider", "microsoft.github.io/monaco-editor/", "ok", ok),
        ("Code - OSS (microsoft/vscode, MIT vs MS binary license)", "github.com/microsoft/vscode", "ok", ok),
        ("LLVM NVPTX (nvptx64-nvidia-cuda, ptx_kernel)", "llvm.org/docs/NVPTXUsage.html", "ok", ok),
        ("CUDA __global__ kernel specifier", "docs.nvidia.com/cuda/", "ok", ok),
        ("rustup toolchain manager model", "rust-lang.github.io/rustup/", "ok", ok),
        ("MCP servers &amp; rust-sdk (rmcp)", "github.com/modelcontextprotocol/", "ok", ok),
        ("Standard Webhooks (Svix) &amp; GitHub Webhooks", "standardwebhooks.com / docs.github.com", "ok", ok),
        ("Stack Exchange API (CC BY-SA attribution)", "api.stackexchange.com/docs", "ok", ok),
        ("HF embeddings: multilingual-e5-small / bge-m3 (MIT)", "huggingface.co", "ok", ok),
        ("Rust Reference NFC / Pratt / LSP 3.17 / IBM z/OS Connect", "doc.rust-lang.org / microsoft.github.io / ibm.com", "recheck", rw),
        ("code-oss-dev/code fork", "github.com/code-oss-dev/code", "unconf", no),
        ("GnuCOBOL COBOL → C (anti-bot HTTP 403)", "gnucobol.sourceforge.io", "unconf", no),
        ("VRAM/RAM for Qwen2.5-Coder / SmolLM2 on modest GPU", "prototipo-v0.5/FONTES.md", "unconf", no),
    ]
    body = "".join(
        f'<tr><td>{f}</td><td><code>{s}</code></td><td class="{cls}">{st}</td></tr>'
        for f, s, cls, st in rows
    )
    return f"<table><thead><tr><th>{h[0]}</th><th>{h[1]}</th><th>{h[2]}</th></tr></thead><tbody>{body}</tbody></table>"


def build_pt() -> str:
    return f"""
<div class="cover">
  <div>
    <div class="cover-badge">Documentação Oficial · v0.3 · Especificação v0.0.1</div>
    <h1>Português</h1>
    <p class="subtitle">Linguagem de programação multiparadigma com superfície de linguagem natural controlada (Português, English e Español), núcleo compilador em Rust e geração determinística de JavaScript ES Modules.</p>
    <div class="cover-code">idioma português
// Primeiro programa oficial
função principal() {{
    constante nome = "Matheus"
    escreva("Olá, {{nome}}!")
    para número em 1..=5 {{
        escreva(número)
    }}
    escreva("Bem-vindo à linguagem Português!")
}}</div>
  </div>
  <div class="cover-meta">
    <div>Edição<strong>Português (BR)</strong></div>
    <div>Data<strong>24 de dezembro de 2026</strong></div>
    <div>Licença<strong>MIT OR Apache-2.0</strong></div>
    <div>Compilador<strong>Rust (sem I/O no núcleo)</strong></div>
    <div>Destino MVP<strong>JavaScript (.mjs) + ECMA-426</strong></div>
    <div>Legado<strong>prototipo-v0.5 (regex/ML)</strong></div>
  </div>
</div>

<h1 class="section">Sumário</h1>
<div class="toc-box">
  <ul class="toc">
    <li><span><span class="num">01</span> Visão, DNA e Princípios Fundamentais</span></li>
    <li><span><span class="num">02</span> Instalação, CLI <code>ptg</code> e Status do Ambiente</span></li>
    <li><span><span class="num">03</span> Arquitetura do Compilador e Pipeline</span></li>
    <li><span><span class="num">04</span> Referência Léxica Multilíngue (PT / EN / ES)</span></li>
    <li><span><span class="num">05</span> Gramática Formal EBNF e Precedência Pratt</span></li>
    <li><span><span class="num">06</span> Sistema de Tipos e Semântica de Execução</span></li>
    <li><span><span class="num">07</span> Guia Prático, Destinos Web/Backend e Tradução</span></li>
    <li><span><span class="num">08</span> Catálogo Completo de Diagnósticos (PTG-XXXX)</span></li>
    <li><span><span class="num">09</span> Acessibilidade Cognitiva</span></li>
    <li><span><span class="num">10</span> Estratégia de IDE Própria: Monaco, Monarch e Code - OSS</span></li>
    <li><span><span class="num">11</span> Ecossistema, IA Local e Roadmap (v0.4 → v3.x)</span></li>
    <li><span><span class="num">12</span> Fontes Oficiais Verificadas, Licenças e Legado v0.5</span></li>
  </ul>
</div>

<div class="callout info">
  <strong>Transparência de engenharia:</strong> Este manual separa claramente o que <strong>já está implementado</strong> no MVP em Rust (v0.1–v0.3) do que pertence ao <strong>roadmap planejado</strong> (v0.4–v3.x) e ao protótipo legado <code>prototipo-v0.5/</code>.
</div>

<h1 class="section">1. Visão, DNA e Princípios Fundamentais</h1>
<p>A linguagem <strong>Português</strong> (extensão <code>.ptg</code>, CLI <code>ptg</code>) nasceu para reduzir a barreira entre o pensamento humano e o desenvolvimento de software real. Em vez de depender de uma IA que gera código opaco, a pessoa escreve em <strong>linguagem natural controlada</strong> (Português, English ou Español), e o compilador gera código real determinístico, comentado linha a linha com a origem.</p>

<div class="grid-2">
  <div class="card"><h3>Única fonte da verdade</h3><p>O arquivo <code>.ptg</code> é sempre a origem. O código em <code>gerado/&lt;destino&gt;/</code> nunca é editado à mão e é recriado a cada compilação.</p></div>
  <div class="card"><h3>Acessibilidade desde o dia 1</h3><p>Projetada para apoiar pessoas com TDAH, autismo, dislexia ou deficiência intelectual: uma ideia por linha, chaves <code>{{}}</code> explícitas e erros simples.</p></div>
  <div class="card"><h3>Compilador 100% CPU e offline</h3><p>Compilar e verificar <code>.ptg</code> não exige GPU nem LLM. Qualquer assistente de IA local será opcional e sob demanda (RAG, v0.6+).</p></div>
  <div class="card"><h3>Segurança básica sem travar o MVP</h3><p>Sem <code>eval</code>, escape seguro de palavras reservadas JS, zero instalação silenciosa e consultas SQL parametrizadas quando entrar PostgreSQL.</p></div>
</div>

<h2>DNA tecnológico planejado</h2>
<table>
  <thead><tr><th>Referência</th><th>O que incorpora</th><th>Status no repositório</th></tr></thead>
  <tbody>
    <tr><td>Python</td><td>Simplicidade, legibilidade, divisão <code>/</code> sempre real</td><td>Parcial no MVP v0.3</td></tr>
    <tr><td>TypeScript</td><td>Tipagem estática, forte e inferida antes de gerar JS</td><td>Implementado no MVP v0.3</td></tr>
    <tr><td>JavaScript / Node.js</td><td>Saída <code>.mjs</code> determinística, execução local e web</td><td>Implementado no MVP v0.3</td></tr>
    <tr><td>Rust</td><td>Compilador seguro (<code>unsafe_code = "forbid"</code>), imutabilidade padrão</td><td>Implementado no MVP v0.3</td></tr>
    <tr><td>R / PyTorch / scikit-learn</td><td>Estatística, vetores, ML e redes neurais</td><td>Scripts legados em <code>prototipo-v0.5/ia/</code> (v0.8)</td></tr>
    <tr><td>React / PostgreSQL</td><td>Interfaces declarativas e tabelas/SQL parametrizado</td><td>Roadmap v0.5 / v0.9</td></tr>
    <tr><td>WebAssembly / LLVM / CUDA</td><td>Execução multiplataforma, nativo e GPU via NVPTX</td><td>Roadmap v1.x / v2.x</td></tr>
    <tr><td>COBOL / Mainframe</td><td>GnuCOBOL (❌ não confirmado) e REST via IBM z/OS Connect (⚠️)</td><td>Roadmap v3.x</td></tr>
  </tbody>
</table>

<div class="page-break"></div>

<h1 class="section">2. Instalação, CLI <code>ptg</code> e Status do Ambiente</h1>
<h2>Pré-requisitos para compilar o compilador</h2>
<ul>
  <li><strong>Rust / Cargo</strong> (testado com Cargo <code>1.100.1</code>, edição 2021, <code>rust-version = "1.75"</code>).</li>
  <li><strong>Node.js</strong> no <code>PATH</code> para executar arquivos <code>.mjs</code> e testes golden (testado com Node <code>v24.14.0</code>).</li>
  <li><strong>Windows (MSVC):</strong> Build Tools com C++ <strong>e</strong> <em>Windows 10/11 SDK</em> (fornece <code>kernel32.lib</code>).</li>
</ul>

<div class="callout warn">
  <strong>Status verificado nesta máquina (24/12/2026):</strong> <code>cargo fmt --check</code>, <code>cargo check --workspace --all-targets</code>, <code>cargo clippy --workspace --all-targets -- -D warnings</code> e <code>cargo doc</code> passaram com <code>exit=0</code>. A etapa de linkagem de <code>cargo test</code> e do binário <code>ptg</code> está <strong>bloqueada</strong> porque o VS 2026 BuildTools local não possui o Windows SDK (<code>LNK1181: kernel32.lib</code>). Nada foi instalado automaticamente sem consentimento.
</div>

<h2>Comandos da CLI <code>ptg</code></h2>
<table>
  <thead><tr><th>Comando (PT)</th><th>Aliases (EN / ES)</th><th>Função</th></tr></thead>
  <tbody>
    <tr><td><code>ptg novo &lt;pasta&gt; [--idioma pt|en|es]</code></td><td><code>new</code> / <code>nuevo</code></td><td>Cria <code>portugues.toml</code>, <code>api.backend.ptg</code> e <code>loja.web.ptg</code></td></tr>
    <tr><td><code>ptg executar &lt;arquivo.ptg&gt; [--verboso]</code></td><td><code>run</code> / <code>ejecutar</code></td><td>Compila para <code>gerado/&lt;destino&gt;/</code> e executa via <code>ExecutorNode</code></td></tr>
    <tr><td><code>ptg compilar &lt;arquivo|pasta&gt; [--destino web|backend] [--saida dir]</code></td><td><code>build</code> / <code>compila</code></td><td>Gera <code>.mjs</code>, <code>.mjs.map</code>, <code>ptg_runtime.mjs</code> e <code>index.html</code> (web)</td></tr>
    <tr><td><code>ptg verificar &lt;arquivo|pasta&gt; [--formato texto|json]</code></td><td><code>check</code> / <code>verifica</code></td><td>Valida sem gerar arquivos; saída texto ou JSON compatível com LSP</td></tr>
    <tr><td><code>ptg observar &lt;pasta|arquivo.ptg&gt;</code></td><td><code>watch</code></td><td>Vigia datas de modificação (300 ms) e recompila só o destino alterado</td></tr>
    <tr><td><code>ptg traduzir &lt;arquivo.ptg&gt; --para pt|en|es [--escrever]</code></td><td><code>translate</code> / <code>traduce</code></td><td>Converte palavras-chave, tipos, nativas e diretiva preservando comentários</td></tr>
    <tr><td><code>ptg versao</code> / <code>ptg ajuda</code></td><td><code>version</code> / <code>help</code> / <code>ayuda</code></td><td>Exibe versão ou ajuda</td></tr>
  </tbody>
</table>

<h2>Códigos de saída e observabilidade</h2>
<ul>
  <li><code>0</code> — sucesso · <code>1</code> — erro de compilação/tradução · <code>2</code> — uso inválido da CLI · <code>3</code> — erro de execução ou ambiente (ex.: <code>PTG-0901</code> Node ausente).</li>
  <li><code>--verboso</code> ou variável <code>PTG_LOG=debug</code> emite métricas estruturadas no <code>stderr</code>: <code>[ptg] fase=compilar arquivo=... destino=... idioma=... tokens=... itens=... ms=...</code>.</li>
</ul>

<h2>Estrutura do workspace</h2>
<pre><code>portugues/
├── Cargo.toml                  # workspace (unsafe_code = "forbid", missing_docs = "warn")
├── compilador/src/             # núcleo puro SEM I/O (idioma, diagnostico, lexico, ast, sintaxe, semantica, mapa_fonte, gerador_js, traducao)
├── terminal/src/               # binário ptg + Adapters (executor, projeto, observador, observabilidade)
├── especificacao/              # especificação v0.0.1 em PT + OVERVIEW.en.md
├── conhecimento/               # catálogo de ecossistema (MCP, HF, webhooks, APIs, GitHub, SO)
├── exemplos/ e testes/casos/   # programas oficiais e casos golden
├── documentacao/               # roadmap, scripts e manuais PDF (PT/EN/ES)
├── .agents/skills/portugues-lang/SKILL.md
└── prototipo-v0.5/             # legado regex + 9 scripts ML (sem Portugol-Studio)</code></pre>

<div class="page-break"></div>

<h1 class="section">3. Arquitetura do Compilador e Pipeline</h1>
<p>A arquitetura separa estritamente o <strong>núcleo puro</strong> (<code>compilador/</code>, sem acesso a disco nem subprocessos) dos <strong>efeitos externos</strong> (<code>terminal/</code>, isolados atrás dos traits <code>Executor</code>, <code>SistemaArquivos</code> e <code>Relogio</code>). Apenas três crates externos são usados no compilador: <code>unicode-ident 1.0.27</code>, <code>unicode-normalization 0.1.26</code> e <code>unicode-security 0.1.3</code>.</p>
{PIPELINE_SVG}

<h2>Responsabilidade de cada módulo</h2>
<table>
  <thead><tr><th>Módulo</th><th>Papel</th><th>Garantia principal</th></tr></thead>
  <tbody>
    <tr><td><code>idioma.rs</code></td><td>Enum <code>Idioma</code>, palavras-chave, tipos, nativas, NFC e dobramento de acentos</td><td>Fonte única do vocabulário PT/EN/ES</td></tr>
    <tr><td><code>diagnostico.rs</code></td><td><code>Posicao</code>, <code>Faixa</code>, <code>Severidade</code> (LSP 1–4), render texto e JSON</td><td>Mensagens curtas, acessíveis e estruturadas</td></tr>
    <tr><td><code>lexico.rs</code></td><td>Tokenização UTF-8, diretiva de idioma, interpolação, UTS #39</td><td>Zero pânico em entrada arbitrária</td></tr>
    <tr><td><code>ast.rs</code></td><td>AST canônica independente do idioma + metadados de origem</td><td>Mesma representação para PT, EN e ES</td></tr>
    <tr><td><code>sintaxe.rs</code></td><td>Descida recursiva + Pratt parsing + recuperação por instrução</td><td>Limite de recursão (128) contra stack overflow</td></tr>
    <tr><td><code>semantica.rs</code></td><td>Escopos léxicos, imutabilidade, inferência e checagem de retorno</td><td>Impede gerar JS com erros de tipo</td></tr>
    <tr><td><code>mapa_fonte.rs</code></td><td>Source Map v3 (ECMA-426) com Base64-VLQ próprio</td><td>Mapeia linhas geradas de volta ao <code>.ptg</code></td></tr>
    <tr><td><code>gerador_js.rs</code></td><td>Emite <code>.mjs</code>, <code>ptg_runtime.mjs</code> e <code>index.html</code> (web)</td><td>Determinismo byte a byte e escape <code>$</code></td></tr>
    <tr><td><code>traducao.rs</code></td><td>Re-lex + substituições reversas por offset de byte</td><td>Preserva comentários, espaços e literais</td></tr>
  </tbody>
</table>

<h2>Sincronização contínua de destinos (<code>backend</code> e <code>web</code>)</h2>
<p>A escolha do destino segue esta prioridade: (1) flag <code>--destino</code> na CLI; (2) seção <code>[destinos]</code> do <code>portugues.toml</code>; (3) sufixo do arquivo (<code>*.web.ptg</code> → <code>gerado/web/</code>; <code>*.backend.ptg</code> ou <code>*.ptg</code> → <code>gerado/backend/</code>). O fluxo é sempre de mão única (<code>.ptg</code> → <code>gerado/</code>): alterar o código fonte e rodar <code>ptg observar</code> regenera apenas o destino afetado.</p>

<div class="callout">
  <strong>Compilar nunca executa código do usuário:</strong> apenas <code>ptg executar</code> chama o Node.js explicitamente. No destino <code>web</code>, o runtime usa <code>textContent</code> (nunca <code>innerHTML</code>), evitando injeção de HTML.
</div>

<div class="page-break"></div>

<h1 class="section">4. Referência Léxica Multilíngue (PT / EN / ES)</h1>
<h2>4.1 Diretiva de idioma por arquivo</h2>
<p>A primeira linha significativa pode declarar o idioma de superfície. Sem diretiva, o padrão é <strong>Português</strong>.</p>
<ul>
  <li>Português: <code>idioma português</code> (ou <code>idioma portugues</code>) — entrada <code>principal()</code></li>
  <li>English: <code>language english</code> — entrada <code>main()</code></li>
  <li>Español: <code>idioma español</code> (ou <code>idioma espanol</code>) — entrada <code>principal()</code></li>
</ul>
<p class="small">Por que por arquivo? Misturar os três idiomas no mesmo arquivo reservaria palavras curtas como <code>e</code>, <code>o</code>, <code>y</code>, <code>en</code>, <code>si</code> e <code>no</code>, impedindo nomes úteis (ex.: coordenada <code>y</code> em Português).</p>

<h2>4.2 Identificadores, acentos e segurança Unicode</h2>
<ul>
  <li><strong>UAX #31:</strong> início com <code>XID_Start</code> ou <code>_</code>; continuação com <code>XID_Continue</code> (<code>unicode-ident</code>).</li>
  <li><strong>NFC:</strong> identificadores são normalizados em Normalization Form C (<code>média</code> composto == <code>me&#x0301;dia</code> decomposto). Acentos são significativos nos nomes escolhidos pela pessoa.</li>
  <li><strong>Acento flexível em palavras-chave:</strong> <code>função</code> e <code>funcao</code>, <code>senão</code> e <code>senao</code>, <code>función</code> e <code>funcion</code> são equivalentes.</li>
  <li><strong>UTS #39:</strong> o compilador emite <code>PTG-0007</code> se dois identificadores tiverem o mesmo <code>skeleton</code> (confusáveis visuais, ex.: <code>a</code> latino vs <code>а</code> cirílico) e <code>PTG-0008</code> para alfabetos misturados.</li>
</ul>

<h2>4.3 Dicionário oficial de palavras reservadas</h2>
{keywords_table("Canônico", "Português", "English", "Español")}

<h2>4.4 Tipos nativos e funções nativas</h2>
{types_builtins_table("Categoria", "Português", "English", "Español")}

<h2>4.5 Literais, escapes, interpolação e comentários</h2>
<ul>
  <li><strong>Inteiro:</strong> dígitos decimais até <code>9007199254740991</code> (<code>2⁵³ - 1</code>). Acima disso → <code>PTG-0005</code>.</li>
  <li><strong>Real:</strong> ponto decimal seguido de dígito (<code>3.14</code>). Em <code>1..=5</code>, o <code>..</code> não é lido como ponto decimal.</li>
  <li><strong>Texto:</strong> aspas duplas <code>"..."</code>. Escapes: <code>\\n</code>, <code>\\t</code>, <code>\\r</code>, <code>\\"</code>, <code>\\\\</code>, <code>\\{{</code>. Interpolação simples: <code>{{identificador}}</code>.</li>
  <li><strong>Comentários:</strong> linha <code>// ...</code> e bloco <code>/* ... */</code> (não aninhado).</li>
  <li><strong>Quebra de linha:</strong> encerra instruções fora de <code>()</code>/<code>[]</code> e quando o token anterior não exige continuação. <code>;</code> é opcional.</li>
</ul>

<div class="page-break"></div>

<h1 class="section">5. Gramática Formal EBNF e Precedência Pratt</h1>
<p>Os blocos são delimitados por chaves <code>{{ }}</code>. O analisador combina descida recursiva para declarações/instruções e <strong>Pratt parsing</strong> (precedência por poder de ligação) para expressões, com limite rígido de 128 níveis de recursão e recuperação de erro por sincronização de instrução.</p>
<pre><code>{html.escape(EBNF)}</code></pre>

<h2>Notas sobre precedência e associatividade</h2>
<ul>
  <li>Operadores binários de aritmética, comparação e lógica são associativos à esquerda.</li>
  <li>Operadores unários (<code>-</code>, <code>não</code>/<code>not</code>/<code>no</code>) têm poder de ligação direito <code>15</code>, acima de <code>* / %</code> e abaixo de chamada/índice (<code>17</code>).</li>
  <li>Intervalos <code>..</code> (exclusivo) e <code>..=</code> (inclusivo) têm precedência entre comparação e soma, permitindo <code>para i em 0..n - 1</code>.</li>
  <li>Atribuição só aceita variável simples (<code>x = ...</code>) ou elemento de lista (<code>lista[i] = ...</code>); outros alvos produzem <code>PTG-0108</code>.</li>
</ul>

<h1 class="section">6. Sistema de Tipos e Semântica de Execução</h1>
<ul>
  <li><strong>Tipagem estática, forte e inferida:</strong> toda variável, chamada, lista e retorno é verificada antes de gerar JavaScript.</li>
  <li><strong>Promoção implícita única:</strong> <code>Inteiro → Real</code>. Nunca ocorre <code>Real → Inteiro</code> nem <code>Texto ↔ Inteiro</code>.</li>
  <li><strong>Divisão <code>/</code>:</strong> sempre retorna <code>Real</code> (ex.: <code>7 / 2 == 3.5</code>, como Python 3).</li>
  <li><strong>Concatenação <code>+</code>:</strong> aceita <code>Texto + Texto → Texto</code>; misturar <code>Texto</code> com <code>Inteiro</code> gera <code>PTG-0203</code> (use interpolação <code>"Valor: {{x}}"</code>).</li>
  <li><strong>Listas:</strong> base <strong>0</strong>. Lista vazia exige anotação (<code>constante a: Lista&lt;Inteiro&gt; = []</code>). Acesso fora dos limites lança <code>RangeError</code> localizado no runtime em vez de retornar <code>undefined</code>.</li>
  <li><strong>Imutabilidade padrão:</strong> prefira <code>constante</code>; reatribuir uma constante gera <code>PTG-0302</code>. A variável do laço <code>para</code> é imutável e restrita ao bloco.</li>
  <li><strong>Funções e ponto de entrada:</strong> funções de topo podem chamar umas às outras em qualquer ordem. Se existir <code>principal()</code> (PT/ES) ou <code>main()</code> (EN), é chamada automaticamente ao final do módulo.</li>
  <li><strong>Escape de palavras reservadas JS:</strong> identificadores iguais às 38 <code>ReservedWord</code> da ECMA-262 §12.7.2 (ou palavras estritas como <code>let</code>/<code>private</code>/<code>eval</code>) recebem sufixo <code>$</code> no JS gerado (ex.: <code>class</code> → <code>class$</code>). Como <code>$</code> não faz parte de <code>XID_Continue</code>, nunca há colisão.</li>
  <li><strong>Booleanos localizados:</strong> <code>escreva(verdadeiro)</code> imprime <code>verdadeiro</code> (PT), <code>true</code> (EN) ou <code>verdadero</code> (ES).</li>
</ul>

<div class="page-break"></div>

<h1 class="section">7. Guia Prático, Destinos Web/Backend e Tradução</h1>
<h2>7.1 Mesmo programa nos três idiomas</h2>
<div class="grid-2">
  <div class="card"><h3>English (<code>hello.ptg</code>)</h3><pre><code>language english
function main() {{
    constant name = "Matheus"
    print("Hello, {{name}}!")
    for number in 1..=5 {{
        print(number)
    }}
}}</code></pre></div>
  <div class="card"><h3>Español (<code>hola.ptg</code>)</h3><pre><code>idioma español
función principal() {{
    constante nombre = "Matheus"
    escribe("¡Hola, {{nombre}}!")
    para número en 1..=5 {{
        escribe(número)
    }}
}}</code></pre></div>
</div>

<h2>7.2 Funções, listas e tipos (<code>media.ptg</code>)</h2>
<pre><code>idioma português
função calcular_media(notas: Lista&lt;Real&gt;) -&gt; Real {{
    variável soma: Real = 0.0
    para nota em notas {{
        soma = soma + nota
    }}
    retorne soma / tamanho(notas)
}}

função principal() {{
    constante notas = [8.0, 9.0, 10.0]
    escreva(calcular_media(notas))  // 9
    escreva(verdadeiro)             // verdadeiro
}}</code></pre>

<h2>7.3 Exemplo do JavaScript gerado (com origem e ECMA-426)</h2>
<pre><code>// GERADO AUTOMATICAMENTE por ptg 0.3.0 — edite ola.ptg, não este arquivo.
// GENERATED — edit ola.ptg, not this file.
import {{ __ptg_escreva, __ptg_texto, __ptg_tamanho, __ptg_adicione, __ptg_indice, __ptg_definir_indice }} from "./ptg_runtime.mjs";

function principal() {{
  // ola.ptg:3 │ constante nome = "Matheus"
  const nome = "Matheus";
  // ola.ptg:4 │ escreva("Olá, {{nome}}!")
  __ptg_escreva(`Olá, ${{__ptg_texto(nome)}}!`);
  // ola.ptg:5 │ para número em 1..=5 {{
  const __ptg_fim_1 = 5;
  for (let número = 1; número &lt;= __ptg_fim_1; número++) {{
    // ola.ptg:6 │ escreva(número)
    __ptg_escreva(número);
  }}
}}

// Ponto de entrada / Entry point
principal();
//# sourceMappingURL=ola.mjs.map</code></pre>

<h2>7.4 Projeto multi-destino e <code>portugues.toml</code></h2>
<pre><code>[projeto]
nome = "projeto-exemplo"
idioma = "pt"

[destinos]
# meu_arquivo.ptg = "web"   # sobrescreve o sufixo padrão</code></pre>
<p>Com <code>api.backend.ptg</code> e <code>loja.web.ptg</code> na mesma pasta, <code>ptg compilar .</code> grava <code>gerado/backend/api.backend.mjs</code> e <code>gerado/web/index.html</code> + <code>loja.web.mjs</code>. Com <code>ptg observar .</code>, salvar apenas <code>loja.web.ptg</code> recompila somente o destino <code>web</code>.</p>

<h2>7.5 Tradução preservando bytes (<code>ptg traduzir</code>)</h2>
<p><code>traducao.rs</code> aplica substituições de trás para frente por offset UTF-8: <strong>comentários, linhas em branco, indentação e literais de texto permanecem intactos</strong>. Se um identificador do usuário coincidir com palavra reservada do idioma de destino (ex.: <code>y</code> de PT para ES), o compilador bloqueia com <code>PTG-0401</code> em vez de gerar código inválido.</p>

<div class="page-break"></div>

<h1 class="section">8. Catálogo Completo de Diagnósticos (<code>PTG-XXXX</code>)</h1>
<p>Exemplo de saída em texto acessível e em JSON compatível com LSP (<code>--formato json</code>; posições JSON são 0-based como exige o protocolo LSP, enquanto texto é 1-based):</p>
<div class="grid-2">
  <div class="card"><h3>Saída em texto</h3><pre><code>ERRO PTG-0201 — Tipos incompatíveis
  --&gt; erro_tipo.ptg:2:28
  |
2 | constante idade: Inteiro = "23"
  |                            ^^^^
Esperávamos um valor do tipo Inteiro, mas encontramos Texto.
Esperado: Inteiro
Recebido: Texto
Correção sugerida: Use um número sem aspas, por exemplo: 23</code></pre></div>
  <div class="card"><h3>Saída JSON (LSP)</h3><pre><code>[{{
  "file": "erro_tipo.ptg",
  "range": {{"start":{{"line":1,"character":27}},"end":{{"line":1,"character":31}}}},
  "severity": 1,
  "code": "PTG-0201",
  "source": "ptg",
  "message": "Esperávamos um valor do tipo Inteiro..."
}}]</code></pre></div>
</div>
{diag_table("pt")}

<div class="page-break"></div>

<h1 class="section">9. Acessibilidade Cognitiva</h1>
<p>Projetada para reduzir carga cognitiva e apoiar pessoas com TDAH, autismo, dislexia ou deficiência intelectual:</p>
<ul>
  <li><strong>Uma ideia por linha:</strong> sem obrigação de <code>;</code>, facilitando leitura visual e pausas.</li>
  <li><strong>Previsibilidade total:</strong> a mesma frase gera sempre o mesmo resultado (sem coerções escondidas).</li>
  <li><strong>Palavras em vez de símbolos obscuros:</strong> <code>e</code>, <code>ou</code>, <code>não</code>, <code>para</code>, <code>em</code> em vez de <code>&&</code>, <code>||</code>, <code>!</code>.</li>
  <li><strong>Acentos flexíveis nas palavras-chave:</strong> evita interrupção por erro de acentuação.</li>
  <li><strong>Diagnósticos humanos:</strong> máximo de 3 frases diretas, indicador <code>^</code> exato, sugestão prática e tom neutro.</li>
  <li><strong>Página <code>web</code> acessível:</strong> contraste adaptativo (<code>prefers-color-scheme</code>), tipografia limpa e contêiner <code>role="log" aria-live="polite"</code>.</li>
</ul>

<h1 class="section">10. Estratégia de IDE Própria: Monaco, Monarch e Code - OSS</h1>
<p>A criação de uma IDE própria para a linguagem Português segue uma evolução em <strong>3 etapas realistas</strong>:</p>
<table>
  <thead><tr><th>Etapa</th><th>Base tecnológica</th><th>Vantagens e requisitos</th></tr></thead>
  <tbody>
    <tr><td><strong>1. Estúdio Web/Leve</strong></td><td><strong>Monaco Editor</strong> (MIT) + gramática <strong>Monarch</strong> + diagnósticos JSON</td><td>Roda em qualquer navegador/PC leve; sem fork pesado; o mesmo editor base do VS Code.</td></tr>
    <tr><td><strong>2. Extensão + LSP</strong></td><td>VS Code / <strong>VSCodium</strong> (MIT, Open VSX) + servidor LSP em Rust</td><td>Autocomplete, go-to-definition, hover e erros em tempo real; opcional servidor MCP (<code>rmcp</code>).</td></tr>
    <tr><td><strong>3. Fork próprio</strong></td><td><strong>Code - OSS</strong> (<code>microsoft/vscode</code>, licença MIT)</td><td>Requer Node do <code>.nvmrc</code>, Python 3.11, Git Bash, C++ Build Tools + Windows SDK; obrigatório remover marca/logo Microsoft e usar Open VSX.</td></tr>
  </tbody>
</table>
<div class="callout warn">
  <strong>Sobre <code>github.com/code-oss-dev/code</code>:</strong> não foi possível confirmar a origem/manutenção desse repositório específico (marcado como <strong>NÃO CONFIRMADO</strong>). A base oficial aberta do Code - OSS é <code>github.com/microsoft/vscode</code> (MIT); binários oficiais do "Visual Studio Code" usam licença proprietária da Microsoft e marcas registradas.
</div>

<h2>Exemplo real de gramática Monarch para <code>.ptg</code></h2>
<p class="small">Nota de API verificada: o método oficial é <code>monaco.languages.setMonarchTokensProvider(id, def)</code>.</p>
<pre><code>{html.escape(MONARCH_SNIPPET)}</code></pre>

<div class="page-break"></div>

<h1 class="section">11. Ecossistema, IA Local e Roadmap (v0.4 → v3.x)</h1>
<h2>Camada opcional de IA local e base de conhecimento (v0.6+)</h2>
<ul>
  <li><strong>Sem exigir GPU para programar:</strong> o compilador roda 100% em CPU.</li>
  <li><strong>LLM local sob demanda via RAG</strong> (não <em>fine-tuning</em>): modelos compactos quantizados GGUF (<code>Qwen2.5-Coder</code> 0.5B/1.5B, <code>SmolLM2</code> via Ollama ou <code>llama.cpp</code>) com embeddings multilíngues MIT (<code>intfloat/multilingual-e5-small</code> ou <code>BAAI/bge-m3</code>). Consumo real de VRAM/RAM: <strong>❌ NÃO CONFIRMADO</strong> até medir no hardware alvo.</li>
  <li><strong>Base curada <code>conhecimento/</code>:</strong> separa docs oficiais (primárias), boas práticas (validadas por teste), regras de negócio por domínio e trechos secundários de GitHub/Stack Overflow (exigindo URL, data e atribuição CC BY-SA).</li>
</ul>

<h2>MCPs, APIs e Webhooks catalogados (<code>conhecimento/catalogo-ecossistema.md</code>)</h2>
<ul>
  <li><strong>MCP:</strong> <code>modelcontextprotocol/servers</code> (filesystem, fetch; nota: <code>server-postgres</code> em transição/arquivado) e SDK oficial Rust <code>modelcontextprotocol/rust-sdk</code> (<code>rmcp</code>).</li>
  <li><strong>Webhooks &amp; APIs:</strong> <strong>Standard Webhooks</strong> (<code>webhook-id</code>, <code>webhook-timestamp</code>, <code>webhook-signature</code> HMAC-SHA256), OpenAPI 3.1, GitHub Webhooks/REST API (<code>@octokit/webhooks</code>) e Stack Exchange API (CC BY-SA).</li>
  <li><strong>Ecossistema Rust (futuro LSP/IDE):</strong> <code>tower-lsp</code> / <code>lsp-server</code>, <code>logos</code>, <code>chumsky</code>, <code>tree-sitter</code>, <code>oxc</code>, <code>swc</code>.</li>
</ul>

<h2>Roadmap consolidado</h2>
<table>
  <thead><tr><th>Versão</th><th>Status</th><th>Entregas principais</th></tr></thead>
  <tbody>
    <tr><td>v0.0.1</td><td class="ok">Concluído</td><td>Especificação formal EBNF, léxico PT/EN/ES, tipos, diagnósticos, acessibilidade</td></tr>
    <tr><td>v0.1–v0.3</td><td class="ok">Implementado</td><td>Compilador Rust, JS <code>.mjs</code> + ECMA-426, destinos <code>backend</code>/<code>web</code>, <code>observar</code>, <code>traduzir</code></td></tr>
    <tr><td>v0.4</td><td>Planejado</td><td>Biblioteca padrão, <code>Inteiro</code> 64 bits (<code>BigInt</code>), interpolação com expressões</td></tr>
    <tr><td>v0.5</td><td>Planejado</td><td>Módulos, <code>Resultado</code>/<code>escolha</code>, HTTP, <code>ptg pacote adicionar</code>, Standard Webhooks, DSL de tabelas PostgreSQL</td></tr>
    <tr><td>v0.6</td><td>Planejado</td><td>LSP + extensão VS Code/VSCodium + Estúdio Monaco/Monarch + MCP (<code>rmcp</code>) + RAG/LLM local</td></tr>
    <tr><td>v0.7</td><td>Planejado</td><td><code>ptg ambiente</code> estilo <code>rustup</code> (instalação somente com confirmação explícita)</td></tr>
    <tr><td>v0.8</td><td>Planejado</td><td>Porta dos 9 algoritmos ML do legado <code>prototipo-v0.5/ia/</code> (PyTorch, scikit-learn, NumPy)</td></tr>
    <tr><td>v0.9</td><td>Planejado</td><td>Componentes declarativos React e driver PostgreSQL completo</td></tr>
    <tr><td>v1.x</td><td>Planejado</td><td>Backend WebAssembly; adaptadores Python e R</td></tr>
    <tr><td>v2.x</td><td>Planejado</td><td>LLVM nativo; GPU NVIDIA via LLVM NVPTX (<code>nvptx64-nvidia-cuda</code>, <code>ptx_kernel</code>)</td></tr>
    <tr><td>v3.x</td><td>Planejado</td><td>COBOL via GnuCOBOL (❌ não confirmado) e mainframe via REST / IBM z/OS Connect (⚠️ reverificar)</td></tr>
  </tbody>
</table>

<div class="page-break"></div>

<h1 class="section">12. Fontes Oficiais Verificadas, Licenças e Legado v0.5</h1>
<p>Seguindo a regra anti-alucinação do projeto, toda afirmação técnica externa tem status explícito. Páginas bloqueadas por proteção anti-bot (ex.: GnuCOBOL) não são contornadas.</p>
{sources_table("pt")}

<h2>Nota sobre o legado <code>prototipo-v0.5/</code></h2>
<p>O pacote <code>Portugues-0.5.zip</code> foi preservado em <code>prototipo-v0.5/</code> (118 arquivos) apenas para consulta histórica. O antigo <code>motor.js</code> é um gerador baseado em expressões regulares, sem lexer, parser, AST ou sistema de tipos. A pasta <code>referencias/Portugol-Studio/</code> foi <strong>excluída</strong> por conter <code>LICENSE.md</code> em LGPL v3 e selo GPL no README (hashes correspondentes em <code>SHA256SUMS.txt</code> não conferem mais).</p>

<h2>Licença deste projeto</h2>
<p>O compilador Rust, a especificação e esta documentação são distribuídos sob dupla licença <strong>MIT OR Apache-2.0</strong> (<code>LICENSE-MIT</code> e <code>LICENSE-APACHE</code>).</p>
"""


def build_en() -> str:
    return f"""
<div class="cover">
  <div>
    <div class="cover-badge">Official Documentation · v0.3 · Specification v0.0.1</div>
    <h1>Português</h1>
    <p class="subtitle">A statically typed programming language with a controlled natural-language surface (Portuguese, English, and Spanish), compiled by a pure Rust core into deterministic JavaScript ES Modules.</p>
    <div class="cover-code">language english
// Official first program
function main() {{
    constant name = "Matheus"
    print("Hello, {{name}}!")
    for number in 1..=5 {{
        print(number)
    }}
    print("Welcome to the Português language!")
}}</div>
  </div>
  <div class="cover-meta">
    <div>Edition<strong>English</strong></div>
    <div>Date<strong>December 24, 2026</strong></div>
    <div>License<strong>MIT OR Apache-2.0</strong></div>
    <div>Compiler<strong>Pure Rust (no I/O in core)</strong></div>
    <div>MVP Target<strong>JavaScript (.mjs) + ECMA-426</strong></div>
    <div>Legacy<strong>prototipo-v0.5 (regex/ML)</strong></div>
  </div>
</div>

<h1 class="section">Table of Contents</h1>
<div class="toc-box">
  <ul class="toc">
    <li><span><span class="num">01</span> Vision, DNA, and Core Principles</span></li>
    <li><span><span class="num">02</span> Installation, <code>ptg</code> CLI, and Environment Status</span></li>
    <li><span><span class="num">03</span> Compiler Architecture and Pipeline</span></li>
    <li><span><span class="num">04</span> Multilingual Lexical Reference (PT / EN / ES)</span></li>
    <li><span><span class="num">05</span> Formal EBNF Grammar and Pratt Precedence</span></li>
    <li><span><span class="num">06</span> Type System and Execution Semantics</span></li>
    <li><span><span class="num">07</span> Practical Guide, Web/Backend Targets, and Translation</span></li>
    <li><span><span class="num">08</span> Complete Diagnostics Catalog (PTG-XXXX)</span></li>
    <li><span><span class="num">09</span> Cognitive Accessibility</span></li>
    <li><span><span class="num">10</span> Custom IDE Strategy: Monaco, Monarch, and Code - OSS</span></li>
    <li><span><span class="num">11</span> Ecosystem, Local AI, and Roadmap (v0.4 → v3.x)</span></li>
    <li><span><span class="num">12</span> Verified Official Sources, Licenses, and Legacy v0.5</span></li>
  </ul>
</div>

<div class="callout info">
  <strong>Engineering transparency:</strong> This manual strictly separates what is <strong>already implemented</strong> in the Rust MVP (v0.1–v0.3) from the <strong>planned roadmap</strong> (v0.4–v3.x) and the legacy <code>prototipo-v0.5/</code> template prototype.
</div>

<h1 class="section">1. Vision, DNA, and Core Principles</h1>
<p><strong>Português</strong> (extension <code>.ptg</code>, CLI <code>ptg</code>) lowers the barrier between human reasoning and production software engineering. Instead of relying on opaque AI-generated code, developers author <strong>controlled natural language</strong> (Portuguese, English, or Spanish) while the compiler emits deterministic, readable backend code commented line-by-line back to the source.</p>

<div class="grid-2">
  <div class="card"><h3>Single source of truth</h3><p>The <code>.ptg</code> file is always authoritative. Output under <code>gerado/&lt;target&gt;/</code> is derived, never hand-edited, and regenerated on change.</p></div>
  <div class="card"><h3>Accessibility by design</h3><p>Built to support neurodivergent learners (ADHD, autism, dyslexia, intellectual disabilities): one idea per line, explicit <code>{{}}</code> braces, plain error messages.</p></div>
  <div class="card"><h3>100% CPU, offline compiler</h3><p>Compiling and checking <code>.ptg</code> requires no GPU or LLM. Any local AI assistant is strictly optional and on-demand (RAG, v0.6+).</p></div>
  <div class="card"><h3>Foundational safety from day 1</h3><p>No <code>eval</code>, safe escaping of ECMAScript reserved words, zero silent installs, and parameterized SQL when PostgreSQL arrives.</p></div>
</div>

<h2>Planned technology DNA</h2>
<table>
  <thead><tr><th>Reference</th><th>Borrowed characteristic</th><th>Repository status</th></tr></thead>
  <tbody>
    <tr><td>Python</td><td>Simplicity, readability, <code>/</code> division always yields <code>Real</code></td><td>Partial in MVP v0.3</td></tr>
    <tr><td>TypeScript</td><td>Static, strong, inferred type checking prior to JS emit</td><td>Implemented in MVP v0.3</td></tr>
    <tr><td>JavaScript / Node.js</td><td>Deterministic <code>.mjs</code> ES Modules, local and web execution</td><td>Implemented in MVP v0.3</td></tr>
    <tr><td>Rust</td><td>Safe compiler (<code>unsafe_code = "forbid"</code>), immutable by default</td><td>Implemented in MVP v0.3</td></tr>
    <tr><td>R / PyTorch / scikit-learn</td><td>Statistics, vectors, ML, neural networks</td><td>Legacy scripts in <code>prototipo-v0.5/ia/</code> (v0.8)</td></tr>
    <tr><td>React / PostgreSQL</td><td>Declarative UI and table DSL / parameterized SQL</td><td>Roadmap v0.5 / v0.9</td></tr>
    <tr><td>WebAssembly / LLVM / CUDA</td><td>Portable Wasm, native binaries, GPU via NVPTX</td><td>Roadmap v1.x / v2.x</td></tr>
    <tr><td>COBOL / Mainframe</td><td>GnuCOBOL (❌ unconfirmed) and REST via IBM z/OS Connect (⚠️)</td><td>Roadmap v3.x</td></tr>
  </tbody>
</table>

<div class="page-break"></div>

<h1 class="section">2. Installation, <code>ptg</code> CLI, and Environment Status</h1>
<h2>Prerequisites</h2>
<ul>
  <li><strong>Rust / Cargo</strong> (verified with Cargo <code>1.100.1</code>, edition 2021, <code>rust-version = "1.75"</code>).</li>
  <li><strong>Node.js</strong> on <code>PATH</code> for running generated <code>.mjs</code> modules and golden tests (verified with Node <code>v24.14.0</code>).</li>
  <li><strong>Windows (MSVC):</strong> Build Tools with C++ <strong>and</strong> the <em>Windows 10/11 SDK</em> (provides <code>kernel32.lib</code>).</li>
</ul>

<div class="callout warn">
  <strong>Verified local status (2026-12-24):</strong> <code>cargo fmt --check</code>, <code>cargo check --workspace --all-targets</code>, <code>cargo clippy --workspace --all-targets -- -D warnings</code>, and <code>cargo doc</code> exited with <code>0</code>. Linking <code>cargo test</code> and the <code>ptg</code> executable is currently <strong>blocked</strong> because local VS 2026 BuildTools lacks the Windows SDK (<code>LNK1181: kernel32.lib</code>). Nothing was installed automatically without consent.
</div>

<h2><code>ptg</code> CLI commands</h2>
<table>
  <thead><tr><th>Command (EN alias)</th><th>PT / ES aliases</th><th>Purpose</th></tr></thead>
  <tbody>
    <tr><td><code>ptg new &lt;dir&gt; [--language pt|en|es]</code></td><td><code>novo</code> / <code>nuevo</code></td><td>Scaffolds <code>portugues.toml</code>, <code>api.backend.ptg</code>, and <code>loja.web.ptg</code></td></tr>
    <tr><td><code>ptg run &lt;file.ptg&gt; [--verbose]</code></td><td><code>executar</code> / <code>ejecutar</code></td><td>Compiles to <code>gerado/&lt;target&gt;/</code> and runs via <code>ExecutorNode</code></td></tr>
    <tr><td><code>ptg build &lt;file|dir&gt; [--target web|backend] [--out dir]</code></td><td><code>compilar</code> / <code>compila</code></td><td>Emits <code>.mjs</code>, <code>.mjs.map</code>, <code>ptg_runtime.mjs</code>, and <code>index.html</code> (web)</td></tr>
    <tr><td><code>ptg check &lt;file|dir&gt; [--format text|json]</code></td><td><code>verificar</code> / <code>verifica</code></td><td>Checks without emitting files; text or LSP-compatible JSON</td></tr>
    <tr><td><code>ptg watch &lt;dir|file.ptg&gt;</code></td><td><code>observar</code></td><td>Polls mtimes (300 ms) and rebuilds only the modified target</td></tr>
    <tr><td><code>ptg translate &lt;file.ptg&gt; --to pt|en|es [--write]</code></td><td><code>traduzir</code> / <code>traduce</code></td><td>Converts keywords, types, builtins, and header keeping comments intact</td></tr>
    <tr><td><code>ptg version</code> / <code>ptg help</code></td><td><code>versao</code> / <code>ajuda</code> / <code>ayuda</code></td><td>Prints version or usage help</td></tr>
  </tbody>
</table>

<h2>Exit codes and observability</h2>
<ul>
  <li><code>0</code> — success · <code>1</code> — compile/translation error · <code>2</code> — invalid CLI usage · <code>3</code> — runtime/environment error (e.g. <code>PTG-0901</code> missing Node).</li>
  <li><code>--verbose</code> or <code>PTG_LOG=debug</code> emits structured key=value logs to stderr: <code>[ptg] fase=compilar arquivo=... destino=... idioma=... tokens=... itens=... ms=...</code>.</li>
</ul>

<h2>Workspace layout</h2>
<pre><code>portugues/
├── Cargo.toml                  # workspace (unsafe_code = "forbid", missing_docs = "warn")
├── compilador/src/             # pure core WITHOUT I/O (idioma, diagnostico, lexico, ast, sintaxe, semantica, mapa_fonte, gerador_js, traducao)
├── terminal/src/               # ptg binary + Adapters (executor, projeto, observador, observabilidade)
├── especificacao/              # formal v0.0.1 spec (PT) + OVERVIEW.en.md
├── conhecimento/               # curated ecosystem catalog (MCP, HF, webhooks, APIs, GitHub, SO)
├── exemplos/ &amp; testes/casos/   # official programs and golden test cases
├── documentacao/               # roadmap, scripts, and PDF manuals (PT/EN/ES)
├── .agents/skills/portugues-lang/SKILL.md
└── prototipo-v0.5/             # legacy regex + 9 ML scripts (Portugol-Studio excluded)</code></pre>

<div class="page-break"></div>

<h1 class="section">3. Compiler Architecture and Pipeline</h1>
<p>The workspace isolates the <strong>pure compiler core</strong> (<code>compilador/</code>, zero filesystem or process calls) from <strong>external effects</strong> (<code>terminal/</code>, behind <code>Executor</code>, <code>SistemaArquivos</code>, and <code>Relogio</code> traits). The compiler depends on only three crates: <code>unicode-ident 1.0.27</code>, <code>unicode-normalization 0.1.26</code>, and <code>unicode-security 0.1.3</code>.</p>
{PIPELINE_SVG}

<h2>Module responsibilities</h2>
<table>
  <thead><tr><th>Module</th><th>Responsibility</th><th>Key guarantee</th></tr></thead>
  <tbody>
    <tr><td><code>idioma.rs</code></td><td><code>Idioma</code> enum, keywords, types, builtins, NFC, accent folding</td><td>Single source for PT/EN/ES vocabulary</td></tr>
    <tr><td><code>diagnostico.rs</code></td><td><code>Posicao</code>, <code>Faixa</code>, <code>Severidade</code> (LSP 1–4), text &amp; JSON renderers</td><td>Short, accessible, structured messages</td></tr>
    <tr><td><code>lexico.rs</code></td><td>UTF-8 scanning, file directive, interpolation, UTS #39 checks</td><td>Zero panics on arbitrary UTF-8 input</td></tr>
    <tr><td><code>ast.rs</code></td><td>Language-independent canonical AST + origin metadata</td><td>Shared representation for PT, EN, and ES</td></tr>
    <tr><td><code>sintaxe.rs</code></td><td>Recursive descent + Pratt parser + statement sync recovery</td><td>Hard nesting cap (128) against overflow</td></tr>
    <tr><td><code>semantica.rs</code></td><td>Lexical scopes, immutability, inference, return-path checking</td><td>Blocks invalid JS generation</td></tr>
    <tr><td><code>mapa_fonte.rs</code></td><td>ECMA-426 Source Map v3 with self-contained Base64-VLQ</td><td>Maps generated lines back to <code>.ptg</code></td></tr>
    <tr><td><code>gerador_js.rs</code></td><td>Emits <code>.mjs</code>, <code>ptg_runtime.mjs</code>, and <code>index.html</code> (web)</td><td>Byte-for-byte determinism &amp; <code>$</code> escaping</td></tr>
    <tr><td><code>traducao.rs</code></td><td>Re-lex + reverse UTF-8 byte-span replacements</td><td>Preserves comments, whitespace, strings</td></tr>
  </tbody>
</table>

<h2>Continuous target sync (<code>backend</code> and <code>web</code>)</h2>
<p>Target selection order: (1) CLI <code>--target</code> flag; (2) <code>[destinos]</code> override in <code>portugues.toml</code>; (3) filename suffix (<code>*.web.ptg</code> → <code>gerado/web/</code>; <code>*.backend.ptg</code> or <code>*.ptg</code> → <code>gerado/backend/</code>). Data flow is strictly one-way (<code>.ptg</code> → <code>gerado/</code>): editing source under <code>ptg watch</code> rebuilds only the affected target.</p>

<div class="callout">
  <strong>Compilation never executes user code:</strong> only <code>ptg run</code> invokes Node.js explicitly. The <code>web</code> runtime writes output via <code>textContent</code> (never <code>innerHTML</code>), preventing HTML injection.
</div>

<div class="page-break"></div>

<h1 class="section">4. Multilingual Lexical Reference (PT / EN / ES)</h1>
<h2>4.1 Per-file language directive</h2>
<p>The first significant line may declare the surface language. Without a directive, <strong>Portuguese</strong> is the default.</p>
<ul>
  <li>Portuguese: <code>idioma português</code> (or <code>idioma portugues</code>) — entry point <code>principal()</code></li>
  <li>English: <code>language english</code> — entry point <code>main()</code></li>
  <li>Spanish: <code>idioma español</code> (or <code>idioma espanol</code>) — entry point <code>principal()</code></li>
</ul>
<p class="small">Why per file? Accepting all three simultaneously would reserve short words like <code>e</code>, <code>o</code>, <code>y</code>, <code>en</code>, <code>si</code>, and <code>no</code>, preventing common user identifiers such as <code>y</code> in Portuguese.</p>

<h2>4.2 Identifiers, accents, and Unicode security</h2>
<ul>
  <li><strong>UAX #31:</strong> start with <code>XID_Start</code> or <code>_</code>; continue with <code>XID_Continue</code> (<code>unicode-ident</code>).</li>
  <li><strong>NFC:</strong> identifiers are normalized to Normalization Form C (composed <code>média</code> == decomposed <code>me&#x0301;dia</code>). Accents remain significant in user identifiers.</li>
  <li><strong>Accent-insensitive keywords:</strong> <code>função</code>/<code>funcao</code>, <code>senão</code>/<code>senao</code>, and <code>función</code>/<code>funcion</code> resolve identically.</li>
  <li><strong>UTS #39:</strong> emits <code>PTG-0007</code> for confusable identifiers sharing a <code>skeleton</code> (e.g., Latin <code>a</code> vs Cyrillic <code>а</code>) and <code>PTG-0008</code> for mixed scripts.</li>
</ul>

<h2>4.3 Official reserved keyword dictionary</h2>
{keywords_table("Canonical", "Portuguese", "English", "Spanish")}

<h2>4.4 Built-in types and functions</h2>
{types_builtins_table("Category", "Portuguese", "English", "Spanish")}

<h2>4.5 Literals, escapes, interpolation, and comments</h2>
<ul>
  <li><strong>Integer:</strong> decimal digits up to <code>9007199254740991</code> (<code>2⁵³ - 1</code>). Higher values emit <code>PTG-0005</code>.</li>
  <li><strong>Real:</strong> decimal point followed by a digit (<code>3.14</code>). In <code>1..=5</code>, <code>..</code> is never consumed as a float dot.</li>
  <li><strong>Text:</strong> double quotes <code>"..."</code>. Escapes: <code>\\n</code>, <code>\\t</code>, <code>\\r</code>, <code>\\"</code>, <code>\\\\</code>, <code>\\{{</code>. Simple interpolation: <code>{{identifier}}</code>.</li>
  <li><strong>Comments:</strong> line <code>// ...</code> and non-nested block <code>/* ... */</code>.</li>
  <li><strong>Newlines:</strong> terminate statements outside <code>()</code>/<code>[]</code> unless the previous token requires continuation. <code>;</code> is optional.</li>
</ul>

<div class="page-break"></div>

<h1 class="section">5. Formal EBNF Grammar and Pratt Precedence</h1>
<p>Blocks are brace-delimited (<code>{{ }}</code>). The parser combines recursive descent for declarations/statements with <strong>Pratt parsing</strong> for expressions, enforcing a hard nesting cap of 128 and statement-level error recovery.</p>
<pre><code>{html.escape(EBNF)}</code></pre>

<h2>Precedence and associativity notes</h2>
<ul>
  <li>Binary arithmetic, comparison, and logical operators are left-associative.</li>
  <li>Unary operators (<code>-</code>, <code>not</code>/<code>não</code>/<code>no</code>) use right binding power <code>15</code>, above <code>* / %</code> and below call/index (<code>17</code>).</li>
  <li>Ranges <code>..</code> (exclusive) and <code>..=</code> (inclusive) sit between comparison and addition, enabling <code>for i in 0..n - 1</code>.</li>
  <li>Assignments accept only simple identifiers (<code>x = ...</code>) or indexed list elements (<code>list[i] = ...</code>); otherwise <code>PTG-0108</code>.</li>
</ul>

<h1 class="section">6. Type System and Execution Semantics</h1>
<ul>
  <li><strong>Static, strong, inferred:</strong> every variable, call, list, and return is type-checked before emitting JavaScript.</li>
  <li><strong>Single implicit widening:</strong> <code>Integer → Real</code>. Never <code>Real → Integer</code> and never <code>Text ↔ Integer</code>.</li>
  <li><strong>Division <code>/</code>:</strong> always returns <code>Real</code> (e.g. <code>7 / 2 == 3.5</code>, like Python 3).</li>
  <li><strong>Concatenation <code>+</code>:</strong> allows <code>Text + Text → Text</code>; mixing <code>Text</code> and <code>Integer</code> emits <code>PTG-0203</code> (use <code>"Value: {{x}}"</code>).</li>
  <li><strong>Lists:</strong> <strong>0-based</strong> indexing. Empty lists require type annotations (<code>constant a: List&lt;Integer&gt; = []</code>). Out-of-bounds access throws a localized <code>RangeError</code> at runtime instead of returning <code>undefined</code>.</li>
  <li><strong>Immutable by default:</strong> reassigning a <code>constant</code> emits <code>PTG-0302</code>. Loop bindings in <code>for</code> are immutable and block-scoped.</li>
  <li><strong>Entry point:</strong> top-level functions support mutual recursion in any order. <code>main()</code> (EN) / <code>principal()</code> (PT/ES) is invoked automatically at module end.</li>
  <li><strong>JS reserved-word escaping:</strong> user identifiers matching ECMA-262 §12.7.2 reserved words (or strict-mode words like <code>let</code>/<code>private</code>/<code>eval</code>) receive a <code>$</code> suffix in emitted JS (<code>class</code> → <code>class$</code>). Because <code>$</code> is outside <code>XID_Continue</code>, collisions are impossible.</li>
  <li><strong>Localized booleans:</strong> prints <code>verdadeiro</code> (PT), <code>true</code> (EN), or <code>verdadero</code> (ES).</li>
</ul>

<div class="page-break"></div>

<h1 class="section">7. Practical Guide, Web/Backend Targets, and Translation</h1>
<h2>7.1 Same program across languages</h2>
<div class="grid-2">
  <div class="card"><h3>Portuguese (<code>ola.ptg</code>)</h3><pre><code>idioma português
função principal() {{
    constante nome = "Matheus"
    escreva("Olá, {{nome}}!")
    para número em 1..=5 {{
        escreva(número)
    }}
}}</code></pre></div>
  <div class="card"><h3>Spanish (<code>hola.ptg</code>)</h3><pre><code>idioma español
función principal() {{
    constante nombre = "Matheus"
    escribe("¡Hola, {{nombre}}!")
    para número en 1..=5 {{
        escribe(número)
    }}
}}</code></pre></div>
</div>

<h2>7.2 Functions, lists, and types (<code>media.ptg</code>)</h2>
<pre><code>language english
function calculate_average(grades: List&lt;Real&gt;) -&gt; Real {{
    variable total: Real = 0.0
    for grade in grades {{
        total = total + grade
    }}
    return total / length(grades)
}}

function main() {{
    constant grades = [8.0, 9.0, 10.0]
    print(calculate_average(grades))  // 9
    print(true)                       // true
}}</code></pre>

<h2>7.3 Generated JavaScript (origin comments + ECMA-426)</h2>
<pre><code>// GERADO AUTOMATICAMENTE por ptg 0.3.0 — edite hello.ptg, não este arquivo.
// GENERATED — edit hello.ptg, not this file.
import {{ __ptg_escreva, __ptg_texto, __ptg_tamanho, __ptg_adicione, __ptg_indice, __ptg_definir_indice }} from "./ptg_runtime.mjs";

function principal() {{
  // hello.ptg:3 │ constant name = "Matheus"
  const name = "Matheus";
  // hello.ptg:4 │ print("Hello, {{name}}!")
  __ptg_escreva(`Hello, ${{__ptg_texto(name)}}!`);
  // hello.ptg:5 │ for number in 1..=5 {{
  const __ptg_fim_1 = 5;
  for (let number = 1; number &lt;= __ptg_fim_1; number++) {{
    // hello.ptg:6 │ print(number)
    __ptg_escreva(number);
  }}
}}

// Ponto de entrada / Entry point
principal();
//# sourceMappingURL=hello.mjs.map</code></pre>

<h2>7.4 Multi-target project and <code>portugues.toml</code></h2>
<pre><code>[projeto]
nome = "sample-project"
idioma = "en"

[destinos]
# app.ptg = "web"   # overrides filename suffix</code></pre>
<p>With <code>api.backend.ptg</code> and <code>loja.web.ptg</code> in one folder, <code>ptg build .</code> emits <code>gerado/backend/api.backend.mjs</code> and <code>gerado/web/index.html</code> + <code>loja.web.mjs</code>. Under <code>ptg watch .</code>, saving only <code>loja.web.ptg</code> rebuilds only the <code>web</code> target.</p>

<h2>7.5 Byte-preserving translation (<code>ptg translate</code>)</h2>
<p><code>traducao.rs</code> applies edits from the end of the UTF-8 buffer backwards: <strong>comments, blank lines, indentation, and string literals stay byte-identical</strong>. If a user identifier collides with a keyword in the target language (e.g. <code>y</code> from PT to ES), translation stops with <code>PTG-0401</code>.</p>

<div class="page-break"></div>

<h1 class="section">8. Complete Diagnostics Catalog (<code>PTG-XXXX</code>)</h1>
<p>Sample output in accessible plain text and LSP-compatible JSON (<code>--format json</code>; JSON positions are 0-based per LSP, text display is 1-based):</p>
<div class="grid-2">
  <div class="card"><h3>Plain-text output</h3><pre><code>ERROR PTG-0201 — Incompatible types
  --&gt; erro_tipo.ptg:2:28
  |
2 | constant age: Integer = "23"
  |                         ^^^^
Expected a value of type Integer, but found Text.
Expected: Integer
Received: Text
Suggested fix: Use a number without quotes, for example: 23</code></pre></div>
  <div class="card"><h3>JSON output (LSP)</h3><pre><code>[{{
  "file": "erro_tipo.ptg",
  "range": {{"start":{{"line":1,"character":24}},"end":{{"line":1,"character":28}}}},
  "severity": 1,
  "code": "PTG-0201",
  "source": "ptg",
  "message": "Expected a value of type Integer, but found Text."
}}]</code></pre></div>
</div>
{diag_table("en")}

<div class="page-break"></div>

<h1 class="section">9. Cognitive Accessibility</h1>
<p>Designed to lower cognitive load and support developers with ADHD, autism, dyslexia, or intellectual disabilities:</p>
<ul>
  <li><strong>One idea per line:</strong> semicolons are optional, making code easier to scan.</li>
  <li><strong>Full predictability:</strong> the same phrase always yields the same behavior without hidden coercions.</li>
  <li><strong>Readable words over cryptic symbols:</strong> <code>and</code>, <code>or</code>, <code>not</code>, <code>for</code>, <code>in</code> instead of <code>&&</code>, <code>||</code>, <code>!</code>.</li>
  <li><strong>Accent-insensitive keywords:</strong> prevents friction when switching keyboards or typing quickly.</li>
  <li><strong>Plain-language diagnostics:</strong> at most 3 short sentences, exact <code>^</code> marker, actionable fix suggestion, neutral tone.</li>
  <li><strong>Accessible <code>web</code> output:</strong> respects <code>prefers-color-scheme</code>, clean spacing, and <code>role="log" aria-live="polite"</code>.</li>
</ul>

<h1 class="section">10. Custom IDE Strategy: Monaco, Monarch, and Code - OSS</h1>
<p>Building a custom IDE for Português follows a <strong>3-stage roadmap</strong>:</p>
<table>
  <thead><tr><th>Stage</th><th>Technology stack</th><th>Trade-offs &amp; requirements</th></tr></thead>
  <tbody>
    <tr><td><strong>1. Lightweight Web Studio</strong></td><td><strong>Monaco Editor</strong> (MIT) + <strong>Monarch</strong> grammar + JSON diagnostics</td><td>Runs on any modest PC/browser; zero giant fork; same core editor powering VS Code.</td></tr>
    <tr><td><strong>2. Extension + LSP</strong></td><td>VS Code / <strong>VSCodium</strong> (MIT, Open VSX) + Rust LSP server</td><td>Autocomplete, go-to-definition, hover, live diagnostics; optional MCP server (<code>rmcp</code>).</td></tr>
    <tr><td><strong>3. Full Code - OSS fork</strong></td><td><strong>Code - OSS</strong> (<code>microsoft/vscode</code>, MIT license)</td><td>Requires Node matching <code>.nvmrc</code>, Python 3.11, Git Bash, C++ Build Tools + Windows SDK; must strip Microsoft trademarks/logos and use Open VSX.</td></tr>
  </tbody>
</table>
<div class="callout warn">
  <strong>About <code>github.com/code-oss-dev/code</code>:</strong> provenance and maintenance status of that repository could not be confirmed (marked <strong>UNCONFIRMED</strong>). The official open-source Code - OSS repo is <code>github.com/microsoft/vscode</code> (MIT); Microsoft's official VS Code binaries use proprietary terms and trademarks.
</div>

<h2>Monarch grammar snippet for <code>.ptg</code></h2>
<p class="small">Verified API note: register grammars with <code>monaco.languages.setMonarchTokensProvider(id, def)</code>.</p>
<pre><code>{html.escape(MONARCH_SNIPPET)}</code></pre>

<div class="page-break"></div>

<h1 class="section">11. Ecosystem, Local AI, and Roadmap (v0.4 → v3.x)</h1>
<h2>Optional local AI layer and knowledge base (v0.6+)</h2>
<ul>
  <li><strong>No GPU required to code:</strong> the <code>ptg</code> compiler runs entirely on CPU.</li>
  <li><strong>On-demand local LLM via RAG</strong> (not fine-tuning): compact quantized GGUF models (<code>Qwen2.5-Coder</code> 0.5B/1.5B, <code>SmolLM2</code> via Ollama or <code>llama.cpp</code>) paired with MIT multilingual embeddings (<code>intfloat/multilingual-e5-small</code> or <code>BAAI/bge-m3</code>). Actual VRAM/RAM usage: <strong>❌ UNCONFIRMED</strong> until benchmarked on target hardware.</li>
  <li><strong>Curated <code>conhecimento/</code> layout:</strong> separates official docs (primary), test-verified best practices, domain business rules, and secondary GitHub/Stack Overflow snippets (requiring URL, date, CC BY-SA attribution, and tests).</li>
</ul>

<h2>Cataloged MCPs, APIs, and Webhooks (<code>conhecimento/catalogo-ecossistema.md</code>)</h2>
<ul>
  <li><strong>MCP:</strong> <code>modelcontextprotocol/servers</code> (filesystem, fetch; note: <code>server-postgres</code> archived/transitioning) and official Rust SDK <code>modelcontextprotocol/rust-sdk</code> (<code>rmcp</code>).</li>
  <li><strong>Webhooks &amp; APIs:</strong> <strong>Standard Webhooks</strong> (<code>webhook-id</code>, <code>webhook-timestamp</code>, <code>webhook-signature</code> HMAC-SHA256), OpenAPI 3.1, GitHub Webhooks/REST API (<code>@octokit/webhooks</code>), and Stack Exchange API (CC BY-SA).</li>
  <li><strong>Rust tooling references:</strong> <code>tower-lsp</code> / <code>lsp-server</code>, <code>logos</code>, <code>chumsky</code>, <code>tree-sitter</code>, <code>oxc</code>, <code>swc</code>.</li>
</ul>

<h2>Consolidated roadmap</h2>
<table>
  <thead><tr><th>Version</th><th>Status</th><th>Deliverables</th></tr></thead>
  <tbody>
    <tr><td>v0.0.1</td><td class="ok">Done</td><td>Formal EBNF, PT/EN/ES lexicon, types, diagnostics, accessibility guide</td></tr>
    <tr><td>v0.1–v0.3</td><td class="ok">Implemented</td><td>Rust compiler, <code>.mjs</code> + ECMA-426, <code>backend</code>/<code>web</code> targets, <code>watch</code>, <code>translate</code></td></tr>
    <tr><td>v0.4</td><td>Planned</td><td>Standard library, 64-bit <code>Integer</code> (<code>BigInt</code>), expression interpolation</td></tr>
    <tr><td>v0.5</td><td>Planned</td><td>Modules, <code>Result</code>/<code>match</code>, HTTP, <code>ptg pacote adicionar</code>, Standard Webhooks, PostgreSQL table DSL</td></tr>
    <tr><td>v0.6</td><td>Planned</td><td>LSP + VS Code/VSCodium ext + Monaco/Monarch Studio + MCP (<code>rmcp</code>) + RAG/local LLM</td></tr>
    <tr><td>v0.7</td><td>Planned</td><td><code>ptg ambiente</code> (<code>rustup</code>-style explicit-consent toolchain manager)</td></tr>
    <tr><td>v0.8</td><td>Planned</td><td>Port the 9 legacy ML scripts from <code>prototipo-v0.5/ia/</code> (PyTorch, scikit-learn, NumPy)</td></tr>
    <tr><td>v0.9</td><td>Planned</td><td>Declarative React components and full PostgreSQL driver</td></tr>
    <tr><td>v1.x</td><td>Planned</td><td>WebAssembly backend; Python and R adapters</td></tr>
    <tr><td>v2.x</td><td>Planned</td><td>Native LLVM backend; NVIDIA GPU via LLVM NVPTX (<code>nvptx64-nvidia-cuda</code>, <code>ptx_kernel</code>)</td></tr>
    <tr><td>v3.x</td><td>Planned</td><td>COBOL via GnuCOBOL (❌ unconfirmed) and mainframe via REST / IBM z/OS Connect (⚠️ re-verify)</td></tr>
  </tbody>
</table>

<div class="page-break"></div>

<h1 class="section">12. Verified Official Sources, Licenses, and Legacy v0.5</h1>
<p>Every external technical claim carries an explicit verification status. Pages gated by anti-bot checks (e.g. GnuCOBOL) are never bypassed and remain marked as unconfirmed.</p>
{sources_table("en")}

<h2>Legacy <code>prototipo-v0.5/</code> note</h2>
<p><code>Portugues-0.5.zip</code> is archived under <code>prototipo-v0.5/</code> (118 files) for historical reference only. The legacy <code>motor.js</code> is a regex template generator without a lexer, parser, AST, or type system. <code>referencias/Portugol-Studio/</code> was <strong>excluded</strong> due to LGPL v3 / GPL licensing notices (so matching entries in <code>SHA256SUMS.txt</code> no longer verify).</p>

<h2>License</h2>
<p>The Rust compiler, specification, and documentation are dual-licensed under <strong>MIT OR Apache-2.0</strong> (<code>LICENSE-MIT</code> and <code>LICENSE-APACHE</code>).</p>
"""


def build_es() -> str:
    return f"""
<div class="cover">
  <div>
    <div class="cover-badge">Documentación Oficial · v0.3 · Especificación v0.0.1</div>
    <h1>Português</h1>
    <p class="subtitle">Lenguaje de programación con tipado estático y superficie de lenguaje natural controlado (Português, English y Español), compilado por un núcleo en Rust hacia módulos ES de JavaScript deterministas.</p>
    <div class="cover-code">idioma español
// Primer programa oficial
función principal() {{
    constante nombre = "Matheus"
    escribe("¡Hola, {{nombre}}!")
    para número en 1..=5 {{
        escribe(número)
    }}
    escribe("¡Bienvenido al lenguaje Português!")
}}</div>
  </div>
  <div class="cover-meta">
    <div>Edición<strong>Español</strong></div>
    <div>Fecha<strong>24 de diciembre de 2026</strong></div>
    <div>Licencia<strong>MIT OR Apache-2.0</strong></div>
    <div>Compilador<strong>Rust puro (sin E/S en el núcleo)</strong></div>
    <div>Destino MVP<strong>JavaScript (.mjs) + ECMA-426</strong></div>
    <div>Legado<strong>prototipo-v0.5 (regex/ML)</strong></div>
  </div>
</div>

<h1 class="section">Índice</h1>
<div class="toc-box">
  <ul class="toc">
    <li><span><span class="num">01</span> Visión, ADN y Principios Fundamentales</span></li>
    <li><span><span class="num">02</span> Instalación, CLI <code>ptg</code> y Estado del Entorno</span></li>
    <li><span><span class="num">03</span> Arquitectura del Compilador y Pipeline</span></li>
    <li><span><span class="num">04</span> Referencia Léxica Multilingüe (PT / EN / ES)</span></li>
    <li><span><span class="num">05</span> Gramática Formal EBNF y Precedencia Pratt</span></li>
    <li><span><span class="num">06</span> Sistema de Tipos y Semántica de Ejecución</span></li>
    <li><span><span class="num">07</span> Guía Práctica, Destinos Web/Backend y Traducción</span></li>
    <li><span><span class="num">08</span> Catálogo Completo de Diagnósticos (PTG-XXXX)</span></li>
    <li><span><span class="num">09</span> Accesibilidad Cognitiva</span></li>
    <li><span><span class="num">10</span> Estrategia de IDE Propia: Monaco, Monarch y Code - OSS</span></li>
    <li><span><span class="num">11</span> Ecosistema, IA Local y Hoja de Ruta (v0.4 → v3.x)</span></li>
    <li><span><span class="num">12</span> Fuentes Oficiales Verificadas, Licencias y Legado v0.5</span></li>
  </ul>
</div>

<div class="callout info">
  <strong>Transparencia de ingeniería:</strong> Este manual separa estrictamente lo que <strong>ya está implementado</strong> en el MVP de Rust (v0.1–v0.3) de la <strong>hoja de ruta planificada</strong> (v0.4–v3.x) y del prototipo heredado <code>prototipo-v0.5/</code>.
</div>

<h1 class="section">1. Visión, ADN y Principios Fundamentales</h1>
<p>El lenguaje <strong>Português</strong> (extensión <code>.ptg</code>, CLI <code>ptg</code>) reduce la barrera entre el pensamiento humano y el software real. En lugar de depender de código opaco generado por IA, la persona escribe en <strong>lenguaje natural controlado</strong> (Português, English o Español) y el compilador produce código real determinista, comentado línea por línea con su origen.</p>

<div class="grid-2">
  <div class="card"><h3>Única fuente de la verdad</h3><p>El archivo <code>.ptg</code> siempre manda. El código en <code>gerado/&lt;destino&gt;/</code> nunca se edita a mano y se regenera en cada cambio.</p></div>
  <div class="card"><h3>Accesibilidad desde el día 1</h3><p>Diseñado para apoyar a personas con TDAH, autismo, dislexia o discapacidad intelectual: una idea por línea, llaves <code>{{}}</code> explícitas y errores simples.</p></div>
  <div class="card"><h3>Compilador 100% CPU y sin conexión</h3><p>Compilar y verificar <code>.ptg</code> no requiere GPU ni LLM. Cualquier asistente de IA local será opcional y bajo demanda (RAG, v0.6+).</p></div>
  <div class="card"><h3>Seguridad básica desde el inicio</h3><p>Sin <code>eval</code>, escape seguro de palabras reservadas de JS, cero instalaciones silenciosas y SQL parametrizado cuando llegue PostgreSQL.</p></div>
</div>

<h2>ADN tecnológico planificado</h2>
<table>
  <thead><tr><th>Referencia</th><th>Característica incorporada</th><th>Estado en el repositorio</th></tr></thead>
  <tbody>
    <tr><td>Python</td><td>Simplicidad, legibilidad, división <code>/</code> siempre real</td><td>Parcial en MVP v0.3</td></tr>
    <tr><td>TypeScript</td><td>Tipado estático, fuerte e inferido antes de generar JS</td><td>Implementado en MVP v0.3</td></tr>
    <tr><td>JavaScript / Node.js</td><td>Salida <code>.mjs</code> determinista, ejecución local y web</td><td>Implementado en MVP v0.3</td></tr>
    <tr><td>Rust</td><td>Compilador seguro (<code>unsafe_code = "forbid"</code>), inmutabilidad por defecto</td><td>Implementado en MVP v0.3</td></tr>
    <tr><td>R / PyTorch / scikit-learn</td><td>Estadística, vectores, ML y redes neuronales</td><td>Scripts heredados en <code>prototipo-v0.5/ia/</code> (v0.8)</td></tr>
    <tr><td>React / PostgreSQL</td><td>Interfaces declarativas y DSL de tablas / SQL parametrizado</td><td>Hoja de ruta v0.5 / v0.9</td></tr>
    <tr><td>WebAssembly / LLVM / CUDA</td><td>Wasm portable, binario nativo y GPU vía NVPTX</td><td>Hoja de ruta v1.x / v2.x</td></tr>
    <tr><td>COBOL / Mainframe</td><td>GnuCOBOL (❌ no confirmado) y REST vía IBM z/OS Connect (⚠️)</td><td>Hoja de ruta v3.x</td></tr>
  </tbody>
</table>

<div class="page-break"></div>

<h1 class="section">2. Instalación, CLI <code>ptg</code> y Estado del Entorno</h1>
<h2>Requisitos previos</h2>
<ul>
  <li><strong>Rust / Cargo</strong> (probado con Cargo <code>1.100.1</code>, edición 2021, <code>rust-version = "1.75"</code>).</li>
  <li><strong>Node.js</strong> en el <code>PATH</code> para ejecutar archivos <code>.mjs</code> y pruebas golden (probado con Node <code>v24.14.0</code>).</li>
  <li><strong>Windows (MSVC):</strong> Build Tools con C++ <strong>y</strong> <em>Windows 10/11 SDK</em> (provee <code>kernel32.lib</code>).</li>
</ul>

<div class="callout warn">
  <strong>Estado verificado en este equipo (24/12/2026):</strong> <code>cargo fmt --check</code>, <code>cargo check --workspace --all-targets</code>, <code>cargo clippy --workspace --all-targets -- -D warnings</code> y <code>cargo doc</code> terminaron con <code>exit=0</code>. El enlazado de <code>cargo test</code> y del binario <code>ptg</code> está <strong>bloqueado</strong> porque VS 2026 BuildTools no tiene instalado el Windows SDK (<code>LNK1181: kernel32.lib</code>). No se instaló nada sin consentimiento.
</div>

<h2>Comandos de la CLI <code>ptg</code></h2>
<table>
  <thead><tr><th>Comando (ES)</th><th>Aliases (PT / EN)</th><th>Función</th></tr></thead>
  <tbody>
    <tr><td><code>ptg nuevo &lt;carpeta&gt; [--idioma pt|en|es]</code></td><td><code>novo</code> / <code>new</code></td><td>Crea <code>portugues.toml</code>, <code>api.backend.ptg</code> y <code>loja.web.ptg</code></td></tr>
    <tr><td><code>ptg ejecutar &lt;archivo.ptg&gt; [--verboso]</code></td><td><code>executar</code> / <code>run</code></td><td>Compila a <code>gerado/&lt;destino&gt;/</code> y ejecuta mediante <code>ExecutorNode</code></td></tr>
    <tr><td><code>ptg compila &lt;archivo|carpeta&gt; [--destino web|backend] [--saida dir]</code></td><td><code>compilar</code> / <code>build</code></td><td>Genera <code>.mjs</code>, <code>.mjs.map</code>, <code>ptg_runtime.mjs</code> e <code>index.html</code> (web)</td></tr>
    <tr><td><code>ptg verifica &lt;archivo|carpeta&gt; [--formato texto|json]</code></td><td><code>verificar</code> / <code>check</code></td><td>Valida sin generar archivos; salida texto o JSON compatible con LSP</td></tr>
    <tr><td><code>ptg observar &lt;carpeta|archivo.ptg&gt;</code></td><td><code>watch</code></td><td>Vigila fechas de modificación (300 ms) y recompila solo el destino afectado</td></tr>
    <tr><td><code>ptg traduce &lt;archivo.ptg&gt; --para pt|en|es [--escrever]</code></td><td><code>traduzir</code> / <code>translate</code></td><td>Convierte palabras clave, tipos, nativas y directiva preservando comentarios</td></tr>
    <tr><td><code>ptg version</code> / <code>ptg ayuda</code></td><td><code>versao</code> / <code>ajuda</code> / <code>help</code></td><td>Muestra versión o ayuda</td></tr>
  </tbody>
</table>

<h2>Códigos de salida y observabilidad</h2>
<ul>
  <li><code>0</code> — éxito · <code>1</code> — error de compilación/traducción · <code>2</code> — uso inválido de CLI · <code>3</code> — error de ejecución o entorno (ej.: <code>PTG-0901</code> falta Node).</li>
  <li><code>--verboso</code> o <code>PTG_LOG=debug</code> emite registros estructurados por <code>stderr</code>: <code>[ptg] fase=compilar arquivo=... destino=... idioma=... tokens=... itens=... ms=...</code>.</li>
</ul>

<h2>Estructura del workspace</h2>
<pre><code>portugues/
├── Cargo.toml                  # workspace (unsafe_code = "forbid", missing_docs = "warn")
├── compilador/src/             # núcleo puro SIN E/S (idioma, diagnostico, lexico, ast, sintaxe, semantica, mapa_fonte, gerador_js, traducao)
├── terminal/src/               # binario ptg + Adapters (executor, projeto, observador, observabilidade)
├── especificacao/              # especificación v0.0.1 (PT) + OVERVIEW.en.md
├── conhecimento/               # catálogo de ecosistema (MCP, HF, webhooks, APIs, GitHub, SO)
├── exemplos/ y testes/casos/   # programas oficiales y casos golden
├── documentacao/               # hoja de ruta, scripts y manuales PDF (PT/EN/ES)
├── .agents/skills/portugues-lang/SKILL.md
└── prototipo-v0.5/             # legado regex + 9 scripts ML (sin Portugol-Studio)</code></pre>

<div class="page-break"></div>

<h1 class="section">3. Arquitectura del Compilador y Pipeline</h1>
<p>La arquitectura aísla estrictamente el <strong>núcleo puro</strong> (<code>compilador/</code>, sin disco ni subprocesos) de los <strong>efectos externos</strong> (<code>terminal/</code>, detrás de los traits <code>Executor</code>, <code>SistemaArquivos</code> y <code>Relogio</code>). El compilador solo depende de tres crates: <code>unicode-ident 1.0.27</code>, <code>unicode-normalization 0.1.26</code> y <code>unicode-security 0.1.3</code>.</p>
{PIPELINE_SVG}

<h2>Responsabilidades por módulo</h2>
<table>
  <thead><tr><th>Módulo</th><th>Responsabilidad</th><th>Garantía clave</th></tr></thead>
  <tbody>
    <tr><td><code>idioma.rs</code></td><td>Enum <code>Idioma</code>, palabras clave, tipos, nativas, NFC y plegado de acentos</td><td>Fuente única del vocabulario PT/EN/ES</td></tr>
    <tr><td><code>diagnostico.rs</code></td><td><code>Posicao</code>, <code>Faixa</code>, <code>Severidade</code> (LSP 1–4), render texto y JSON</td><td>Mensajes breves, claros y estructurados</td></tr>
    <tr><td><code>lexico.rs</code></td><td>Análisis UTF-8, directiva de idioma, interpolación, UTS #39</td><td>Cero pánicos con cualquier entrada UTF-8</td></tr>
    <tr><td><code>ast.rs</code></td><td>AST canónica independiente del idioma + metadatos de origen</td><td>Representación compartida PT/EN/ES</td></tr>
    <tr><td><code>sintaxe.rs</code></td><td>Descenso recursivo + Pratt parsing + recuperación por instrucción</td><td>Límite de recursión (128) anti desbordamiento</td></tr>
    <tr><td><code>semantica.rs</code></td><td>Ámbitos léxicos, inmutabilidad, inferencia y rutas de retorno</td><td>Impide generar JS con errores de tipo</td></tr>
    <tr><td><code>mapa_fonte.rs</code></td><td>Source Map v3 (ECMA-426) con Base64-VLQ propio</td><td>Mapea líneas generadas al <code>.ptg</code></td></tr>
    <tr><td><code>gerador_js.rs</code></td><td>Emite <code>.mjs</code>, <code>ptg_runtime.mjs</code> e <code>index.html</code> (web)</td><td>Determinismo byte a byte y escape <code>$</code></td></tr>
    <tr><td><code>traducao.rs</code></td><td>Re-lex + reemplazos inversos por offset de byte</td><td>Preserva comentarios, espacios y literales</td></tr>
  </tbody>
</table>

<h2>Sincronización continua de destinos (<code>backend</code> y <code>web</code>)</h2>
<p>Prioridad de selección: (1) flag <code>--destino</code>; (2) sección <code>[destinos]</code> en <code>portugues.toml</code>; (3) sufijo del archivo (<code>*.web.ptg</code> → <code>gerado/web/</code>; <code>*.backend.ptg</code> o <code>*.ptg</code> → <code>gerado/backend/</code>). El flujo es unidireccional (<code>.ptg</code> → <code>gerado/</code>): al guardar con <code>ptg observar</code> solo se recompila el destino modificado.</p>

<div class="callout">
  <strong>Compilar nunca ejecuta código del usuario:</strong> solo <code>ptg ejecutar</code> invoca Node.js de forma explícita. En el destino <code>web</code>, el runtime usa <code>textContent</code> (nunca <code>innerHTML</code>), evitando inyección HTML.
</div>

<div class="page-break"></div>

<h1 class="section">4. Referencia Léxica Multilingüe (PT / EN / ES)</h1>
<h2>4.1 Directiva de idioma por archivo</h2>
<p>La primera línea significativa puede declarar el idioma de superficie. Sin directiva, el valor predeterminado es <strong>Português</strong>.</p>
<ul>
  <li>Português: <code>idioma português</code> (o <code>idioma portugues</code>) — punto de entrada <code>principal()</code></li>
  <li>English: <code>language english</code> — punto de entrada <code>main()</code></li>
  <li>Español: <code>idioma español</code> (o <code>idioma espanol</code>) — punto de entrada <code>principal()</code></li>
</ul>
<p class="small">¿Por qué por archivo? Mezclar los tres idiomas simultáneamente reservaría palabras cortas como <code>e</code>, <code>o</code>, <code>y</code>, <code>en</code>, <code>si</code> y <code>no</code>, impidiendo identificadores comunes (p. ej. la coordenada <code>y</code> en portugués).</p>

<h2>4.2 Identificadores, acentos y seguridad Unicode</h2>
<ul>
  <li><strong>UAX #31:</strong> inicio con <code>XID_Start</code> o <code>_</code>; continuación con <code>XID_Continue</code> (<code>unicode-ident</code>).</li>
  <li><strong>NFC:</strong> los identificadores se normalizan en Normalization Form C (<code>média</code> compuesto == <code>me&#x0301;dia</code> descompuesto). Los acentos siguen siendo significativos en los nombres de usuario.</li>
  <li><strong>Acentos flexibles en palabras clave:</strong> <code>função</code>/<code>funcao</code>, <code>senão</code>/<code>senao</code> y <code>función</code>/<code>funcion</code> equivalen al mismo token.</li>
  <li><strong>UTS #39:</strong> emite <code>PTG-0007</code> si dos identificadores comparten el mismo <code>skeleton</code> (confundibles visuales, p. ej. <code>a</code> latina vs <code>а</code> cirílica) y <code>PTG-0008</code> por mezcla de alfabetos.</li>
</ul>

<h2>4.3 Diccionario oficial de palabras reservadas</h2>
{keywords_table("Canónico", "Português", "English", "Español")}

<h2>4.4 Tipos nativos y funciones nativas</h2>
{types_builtins_table("Categoría", "Português", "English", "Español")}

<h2>4.5 Literales, escapes, interpolación y comentarios</h2>
<ul>
  <li><strong>Entero:</strong> dígitos decimales hasta <code>9007199254740991</code> (<code>2⁵³ - 1</code>). Valores mayores → <code>PTG-0005</code>.</li>
  <li><strong>Real:</strong> punto decimal seguido de dígito (<code>3.14</code>). En <code>1..=5</code>, <code>..</code> no se interpreta como decimal.</li>
  <li><strong>Texto:</strong> comillas dobles <code>"..."</code>. Escapes: <code>\\n</code>, <code>\\t</code>, <code>\\r</code>, <code>\\"</code>, <code>\\\\</code>, <code>\\{{</code>. Interpolación simple: <code>{{identificador}}</code>.</li>
  <li><strong>Comentarios:</strong> línea <code>// ...</code> y bloque <code>/* ... */</code> (no anidado).</li>
  <li><strong>Saltos de línea:</strong> cierran la instrucción fuera de <code>()</code>/<code>[]</code> cuando el token previo no exige continuación. <code>;</code> es opcional.</li>
</ul>

<div class="page-break"></div>

<h1 class="section">5. Gramática Formal EBNF y Precedencia Pratt</h1>
<p>Los bloques se delimitan con llaves <code>{{ }}</code>. El analizador combina descenso recursivo para declaraciones/instrucciones y <strong>Pratt parsing</strong> para expresiones, con un límite estricto de 128 niveles y recuperación de errores por sincronización.</p>
<pre><code>{html.escape(EBNF)}</code></pre>

<h2>Notas de precedencia y asociatividad</h2>
<ul>
  <li>Los operadores binarios aritméticos, de comparación y lógicos son asociativos a la izquierda.</li>
  <li>Los unarios (<code>-</code>, <code>no</code>/<code>não</code>/<code>not</code>) usan poder de enlace derecho <code>15</code>, sobre <code>* / %</code> y debajo de llamada/índice (<code>17</code>).</li>
  <li>Los rangos <code>..</code> (exclusivo) y <code>..=</code> (inclusivo) quedan entre comparación y suma, permitiendo <code>para i en 0..n - 1</code>.</li>
  <li>La asignación solo acepta variable simple (<code>x = ...</code>) o índice de lista (<code>lista[i] = ...</code>); de lo contrario <code>PTG-0108</code>.</li>
</ul>

<h1 class="section">6. Sistema de Tipos y Semántica de Ejecución</h1>
<ul>
  <li><strong>Estático, fuerte e inferido:</strong> toda variable, llamada, lista y retorno se valida antes de emitir JavaScript.</li>
  <li><strong>Única promoción implícita:</strong> <code>Entero → Real</code>. Nunca <code>Real → Entero</code> ni <code>Texto ↔ Entero</code>.</li>
  <li><strong>División <code>/</code>:</strong> siempre devuelve <code>Real</code> (p. ej. <code>7 / 2 == 3.5</code>, como Python 3).</li>
  <li><strong>Concatenación <code>+</code>:</strong> permite <code>Texto + Texto → Texto</code>; mezclar <code>Texto</code> con <code>Entero</code> produce <code>PTG-0203</code> (usa <code>"Valor: {{x}}"</code>).</li>
  <li><strong>Listas:</strong> índice base <strong>0</strong>. Una lista vacía exige anotación (<code>constante a: Lista&lt;Entero&gt; = []</code>). Índices fuera de rango lanzan <code>RangeError</code> localizado en vez de devolver <code>undefined</code>.</li>
  <li><strong>Inmutabilidad por defecto:</strong> reasignar una <code>constante</code> genera <code>PTG-0302</code>. La variable de <code>para</code> es inmutable y local al bloque.</li>
  <li><strong>Punto de entrada:</strong> las funciones globales admiten recursión mutua en cualquier orden. <code>principal()</code> (ES/PT) o <code>main()</code> (EN) se llama automáticamente al final del módulo.</li>
  <li><strong>Escape de palabras reservadas de JS:</strong> identificadores iguales a las 38 <code>ReservedWord</code> de ECMA-262 §12.7.2 (o palabras de modo estricto como <code>let</code>/<code>private</code>/<code>eval</code>) reciben sufijo <code>$</code> en JS (<code>class</code> → <code>class$</code>). Como <code>$</code> no pertenece a <code>XID_Continue</code>, nunca hay colisiones.</li>
  <li><strong>Booleanos localizados:</strong> imprime <code>verdadeiro</code> (PT), <code>true</code> (EN) o <code>verdadero</code> (ES).</li>
</ul>

<div class="page-break"></div>

<h1 class="section">7. Guía Práctica, Destinos Web/Backend y Traducción</h1>
<h2>7.1 Mismo programa en otros idiomas</h2>
<div class="grid-2">
  <div class="card"><h3>Português (<code>ola.ptg</code>)</h3><pre><code>idioma português
função principal() {{
    constante nome = "Matheus"
    escreva("Olá, {{nome}}!")
    para número em 1..=5 {{
        escreva(número)
    }}
}}</code></pre></div>
  <div class="card"><h3>English (<code>hello.ptg</code>)</h3><pre><code>language english
function main() {{
    constant name = "Matheus"
    print("Hello, {{name}}!")
    for number in 1..=5 {{
        print(number)
    }}
}}</code></pre></div>
</div>

<h2>7.2 Funciones, listas y tipos (<code>media.ptg</code>)</h2>
<pre><code>idioma español
función calcular_media(notas: Lista&lt;Real&gt;) -&gt; Real {{
    variable suma: Real = 0.0
    para nota en notas {{
        suma = suma + nota
    }}
    retorna suma / longitud(notas)
}}

función principal() {{
    constante notas = [8.0, 9.0, 10.0]
    escribe(calcular_media(notas))  // 9
    escribe(verdadero)              // verdadero
}}</code></pre>

<h2>7.3 JavaScript generado (comentarios de origen + ECMA-426)</h2>
<pre><code>// GERADO AUTOMATICAMENTE por ptg 0.3.0 — edite hola.ptg, não este arquivo.
// GENERATED — edit hola.ptg, not this file.
import {{ __ptg_escreva, __ptg_texto, __ptg_tamanho, __ptg_adicione, __ptg_indice, __ptg_definir_indice }} from "./ptg_runtime.mjs";

function principal() {{
  // hola.ptg:3 │ constante nombre = "Matheus"
  const nombre = "Matheus";
  // hola.ptg:4 │ escribe("¡Hola, {{nombre}}!")
  __ptg_escreva(`¡Hola, ${{__ptg_texto(nombre)}}!`);
  // hola.ptg:5 │ para número en 1..=5 {{
  const __ptg_fim_1 = 5;
  for (let número = 1; número &lt;= __ptg_fim_1; número++) {{
    // hola.ptg:6 │ escribe(número)
    __ptg_escreva(número);
  }}
}}

// Ponto de entrada / Entry point
principal();
//# sourceMappingURL=hola.mjs.map</code></pre>

<h2>7.4 Proyecto multidestino y <code>portugues.toml</code></h2>
<pre><code>[projeto]
nome = "proyecto-ejemplo"
idioma = "es"

[destinos]
# mi_archivo.ptg = "web"   # sobrescribe el sufijo</code></pre>
<p>Con <code>api.backend.ptg</code> y <code>loja.web.ptg</code> juntos, <code>ptg compila .</code> genera <code>gerado/backend/api.backend.mjs</code> y <code>gerado/web/index.html</code> + <code>loja.web.mjs</code>. Con <code>ptg observar .</code>, modificar solo <code>loja.web.ptg</code> recompila únicamente el destino <code>web</code>.</p>

<h2>7.5 Traducción conservando bytes (<code>ptg traduce</code>)</h2>
<p><code>traducao.rs</code> aplica ediciones desde el final del buffer UTF-8 hacia atrás: <strong>comentarios, líneas en blanco, sangría y literales de texto permanecen intactos</strong>. Si un identificador del usuario colisiona con una palabra reservada del idioma destino (p. ej. <code>y</code> de PT a ES), se detiene con <code>PTG-0401</code>.</p>

<div class="page-break"></div>

<h1 class="section">8. Catálogo Completo de Diagnósticos (<code>PTG-XXXX</code>)</h1>
<p>Ejemplo de salida en texto accesible y JSON compatible con LSP (<code>--formato json</code>; las posiciones JSON son 0-based según LSP, mientras que en texto son 1-based):</p>
<div class="grid-2">
  <div class="card"><h3>Salida en texto</h3><pre><code>ERRO PTG-0201 — Tipos incompatibles
  --&gt; erro_tipo.ptg:2:27
  |
2 | constante edad: Entero = "23"
  |                          ^^^^
Esperábamos un valor de tipo Entero, pero encontramos Texto.
Esperado: Entero
Recibido: Texto
Corrección sugerida: Usa un número sin comillas, por ejemplo: 23</code></pre></div>
  <div class="card"><h3>Salida JSON (LSP)</h3><pre><code>[{{
  "file": "erro_tipo.ptg",
  "range": {{"start":{{"line":1,"character":25}},"end":{{"line":1,"character":29}}}},
  "severity": 1,
  "code": "PTG-0201",
  "source": "ptg",
  "message": "Esperábamos un valor de tipo Entero, pero encontramos Texto."
}}]</code></pre></div>
</div>
{diag_table("es")}

<div class="page-break"></div>

<h1 class="section">9. Accesibilidad Cognitiva</h1>
<p>Diseñado para reducir la carga cognitiva y apoyar a personas con TDAH, autismo, dislexia o discapacidad intelectual:</p>
<ul>
  <li><strong>Una idea por línea:</strong> el punto y coma <code>;</code> es opcional, facilitando la lectura visual.</li>
  <li><strong>Previsibilidad total:</strong> la misma frase produce siempre el mismo resultado sin conversiones ocultas.</li>
  <li><strong>Palabras claras en lugar de símbolos crípticos:</strong> <code>y</code>, <code>o</code>, <code>no</code>, <code>para</code>, <code>en</code> en vez de <code>&&</code>, <code>||</code>, <code>!</code>.</li>
  <li><strong>Acentos flexibles en palabras clave:</strong> evita bloqueos al escribir rápido.</li>
  <li><strong>Diagnósticos claros:</strong> máximo 3 frases directas, marca <code>^</code> exacta, sugerencia práctica y tono neutro.</li>
  <li><strong>Página <code>web</code> accesible:</strong> respeta <code>prefers-color-scheme</code>, espaciado cómodo y <code>role="log" aria-live="polite"</code>.</li>
</ul>

<h1 class="section">10. Estrategia de IDE Propia: Monaco, Monarch y Code - OSS</h1>
<p>Crear una IDE propia para Português sigue una evolución en <strong>3 etapas</strong>:</p>
<table>
  <thead><tr><th>Etapa</th><th>Base tecnológica</th><th>Ventajas y requisitos</th></tr></thead>
  <tbody>
    <tr><td><strong>1. Estudio Web ligero</strong></td><td><strong>Monaco Editor</strong> (MIT) + gramática <strong>Monarch</strong> + diagnósticos JSON</td><td>Funciona en cualquier PC/navegador modesto; sin fork enorme; mismo motor de editor de VS Code.</td></tr>
    <tr><td><strong>2. Extensión + LSP</strong></td><td>VS Code / <strong>VSCodium</strong> (MIT, Open VSX) + servidor LSP en Rust</td><td>Autocompletado, ir a definición, hover y errores en vivo; servidor MCP opcional (<code>rmcp</code>).</td></tr>
    <tr><td><strong>3. Fork propio</strong></td><td><strong>Code - OSS</strong> (<code>microsoft/vscode</code>, licencia MIT)</td><td>Requiere Node del <code>.nvmrc</code>, Python 3.11, Git Bash, C++ Build Tools + Windows SDK; obliga a retirar marcas/logos de Microsoft y usar Open VSX.</td></tr>
  </tbody>
</table>
<div class="callout warn">
  <strong>Sobre <code>github.com/code-oss-dev/code</code>:</strong> no fue posible confirmar el origen ni mantenimiento de ese repositorio (marcado como <strong>NO CONFIRMADO</strong>). El repositorio abierto oficial de Code - OSS es <code>github.com/microsoft/vscode</code> (MIT); los binarios oficiales de Visual Studio Code usan licencia propietaria y marcas registradas de Microsoft.
</div>

<h2>Ejemplo real de gramática Monarch para <code>.ptg</code></h2>
<p class="small">Nota de API verificada: el método oficial es <code>monaco.languages.setMonarchTokensProvider(id, def)</code>.</p>
<pre><code>{html.escape(MONARCH_SNIPPET)}</code></pre>

<div class="page-break"></div>

<h1 class="section">11. Ecosistema, IA Local y Hoja de Ruta (v0.4 → v3.x)</h1>
<h2>Capa opcional de IA local y base de conocimiento (v0.6+)</h2>
<ul>
  <li><strong>Sin GPU para programar:</strong> el compilador corre 100% en CPU.</li>
  <li><strong>LLM local bajo demanda vía RAG</strong> (no <em>fine-tuning</em>): modelos compactos cuantizados GGUF (<code>Qwen2.5-Coder</code> 0.5B/1.5B, <code>SmolLM2</code> con Ollama o <code>llama.cpp</code>) y embeddings multilingües MIT (<code>intfloat/multilingual-e5-small</code> o <code>BAAI/bge-m3</code>). Consumo real de VRAM/RAM: <strong>❌ NO CONFIRMADO</strong> hasta medir en el equipo destino.</li>
  <li><strong>Base curada <code>conhecimento/</code>:</strong> separa docs oficiales (primarias), buenas prácticas (validadas por pruebas), reglas de negocio por dominio y referencias secundarias de GitHub/Stack Overflow (URL, fecha, atribución CC BY-SA y prueba).</li>
</ul>

<h2>MCPs, APIs y Webhooks catalogados (<code>conhecimento/catalogo-ecossistema.md</code>)</h2>
<ul>
  <li><strong>MCP:</strong> <code>modelcontextprotocol/servers</code> (filesystem, fetch; nota: <code>server-postgres</code> en transición/archivado) y SDK oficial Rust <code>modelcontextprotocol/rust-sdk</code> (<code>rmcp</code>).</li>
  <li><strong>Webhooks y APIs:</strong> <strong>Standard Webhooks</strong> (<code>webhook-id</code>, <code>webhook-timestamp</code>, <code>webhook-signature</code> HMAC-SHA256), OpenAPI 3.1, GitHub Webhooks/REST API (<code>@octokit/webhooks</code>) y Stack Exchange API (CC BY-SA).</li>
  <li><strong>Referencias Rust para LSP/IDE:</strong> <code>tower-lsp</code> / <code>lsp-server</code>, <code>logos</code>, <code>chumsky</code>, <code>tree-sitter</code>, <code>oxc</code>, <code>swc</code>.</li>
</ul>

<h2>Hoja de ruta consolidada</h2>
<table>
  <thead><tr><th>Versión</th><th>Estado</th><th>Entregas principales</th></tr></thead>
  <tbody>
    <tr><td>v0.0.1</td><td class="ok">Completado</td><td>Especificación formal EBNF, léxico PT/EN/ES, tipos, diagnósticos, accesibilidad</td></tr>
    <tr><td>v0.1–v0.3</td><td class="ok">Implementado</td><td>Compilador Rust, <code>.mjs</code> + ECMA-426, destinos <code>backend</code>/<code>web</code>, <code>observar</code>, <code>traduce</code></td></tr>
    <tr><td>v0.4</td><td>Planificado</td><td>Biblioteca estándar, <code>Entero</code> 64 bits (<code>BigInt</code>), interpolación con expresiones</td></tr>
    <tr><td>v0.5</td><td>Planificado</td><td>Módulos, <code>Resultado</code>/<code>escolha</code>, HTTP, <code>ptg pacote adicionar</code>, Standard Webhooks, DSL de tablas PostgreSQL</td></tr>
    <tr><td>v0.6</td><td>Planificado</td><td>LSP + extensión VS Code/VSCodium + Estudio Monaco/Monarch + MCP (<code>rmcp</code>) + RAG/LLM local</td></tr>
    <tr><td>v0.7</td><td>Planificado</td><td><code>ptg ambiente</code> estilo <code>rustup</code> (instalación solo con confirmación explícita)</td></tr>
    <tr><td>v0.8</td><td>Planificado</td><td>Migración de los 9 algoritmos ML de <code>prototipo-v0.5/ia/</code> (PyTorch, scikit-learn, NumPy)</td></tr>
    <tr><td>v0.9</td><td>Planificado</td><td>Componentes declarativos React y driver PostgreSQL completo</td></tr>
    <tr><td>v1.x</td><td>Planificado</td><td>Backend WebAssembly; adaptadores Python y R</td></tr>
    <tr><td>v2.x</td><td>Planificado</td><td>LLVM nativo; GPU NVIDIA vía LLVM NVPTX (<code>nvptx64-nvidia-cuda</code>, <code>ptx_kernel</code>)</td></tr>
    <tr><td>v3.x</td><td>Planificado</td><td>COBOL vía GnuCOBOL (❌ no confirmado) y mainframe vía REST / IBM z/OS Connect (⚠️ reverificar)</td></tr>
  </tbody>
</table>

<div class="page-break"></div>

<h1 class="section">12. Fuentes Oficiales Verificadas, Licencias y Legado v0.5</h1>
<p>Toda afirmación técnica externa incluye su estado de verificación explícito. Las páginas protegidas por controles anti-bot (p. ej. GnuCOBOL) nunca se eluden y permanecen marcadas como no confirmadas.</p>
{sources_table("es")}

<h2>Nota sobre el legado <code>prototipo-v0.5/</code></h2>
<p><code>Portugues-0.5.zip</code> se conserva en <code>prototipo-v0.5/</code> (118 archivos) solo como referencia histórica. El antiguo <code>motor.js</code> genera plantillas con expresiones regulares, sin lexer, parser, AST ni tipos. <code>referencias/Portugol-Studio/</code> fue <strong>excluida</strong> por sus licencias LGPL v3 / GPL (por lo que sus hashes en <code>SHA256SUMS.txt</code> ya no coinciden).</p>

<h2>Licencia</h2>
<p>El compilador Rust, la especificación y esta documentación usan doble licencia <strong>MIT OR Apache-2.0</strong> (<code>LICENSE-MIT</code> y <code>LICENSE-APACHE</code>).</p>
"""


def find_browser() -> str:
    candidates = [
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
    ]
    for path in candidates:
        if os.path.exists(path):
            return path
    raise FileNotFoundError("No Chromium/Edge executable found for PDF rendering.")


def wrap_html(lang_attr: str, title: str, body: str) -> str:
    return (
        f'<!doctype html><html lang="{lang_attr}"><head><meta charset="utf-8">'
        f"<title>{html.escape(title)}</title><style>{CSS}</style></head>"
        f"<body>{body}</body></html>"
    )


def render_pdf(browser: str, html_path: Path, pdf_path: Path) -> None:
    if pdf_path.exists():
        pdf_path.unlink()
    with tempfile.TemporaryDirectory(prefix="ptg_pdf_") as profile:
        tmp_html = Path(profile) / "doc.html"
        tmp_pdf = Path(profile) / "doc.pdf"
        shutil.copyfile(html_path, tmp_html)
        cmd = [
            browser,
            "--headless",
            "--disable-gpu",
            "--no-first-run",
            "--no-default-browser-check",
            "--no-pdf-header-footer",
            f"--print-to-pdf={tmp_pdf}",
            tmp_html.resolve().as_uri(),
        ]
        res = subprocess.run(cmd, capture_output=True, text=True, timeout=90)
        deadline = time.time() + 15
        while (not tmp_pdf.exists() or tmp_pdf.stat().st_size == 0) and time.time() < deadline:
            time.sleep(0.25)
        if not tmp_pdf.exists() or tmp_pdf.stat().st_size == 0:
            raise RuntimeError(
                f"PDF render failed for {pdf_path}: rc={res.returncode} {res.stderr}"
            )
        shutil.copyfile(tmp_pdf, pdf_path)


def main() -> None:
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    HTML_DIR.mkdir(parents=True, exist_ok=True)
    browser = find_browser()

    docs = [
        ("pt-BR", "Português — Documentação Completa (v0.3)", "Portugues-Documentacao-PT", build_pt()),
        ("en", "Português — Complete Documentation (v0.3)", "Portugues-Documentation-EN", build_en()),
        ("es", "Português — Documentación Completa (v0.3)", "Portugues-Documentacion-ES", build_es()),
    ]
    for lang_attr, title, stem, body in docs:
        html_path = HTML_DIR / f"{stem}.html"
        pdf_path = OUT_DIR / f"{stem}.pdf"
        html_path.write_text(wrap_html(lang_attr, title, body), encoding="utf-8")
        render_pdf(browser, html_path, pdf_path)
        print(f"OK {pdf_path} ({pdf_path.stat().st_size} bytes)")


if __name__ == "__main__":
    main()
