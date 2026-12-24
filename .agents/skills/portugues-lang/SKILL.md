---
name: portugues-lang
description: >-
  Use this skill when working on the Português programming language repository
  (.ptg files, the Rust compiler `ptg`, its specification, diagnostics PTG-XXXX,
  multilingual PT/EN/ES keywords, JS code generation or the legacy v0.5 prototype).
---

# Português — convenções do projeto

## Visão (não negociável)
- Frontend = linguagem natural controlada (Português, English, Español); backend = código real gerado.
- `.ptg` é a única fonte da verdade. Código gerado nunca é editado à mão; cada instrução gerada leva
  `// arquivo.ptg:LINHA │ texto original` + source map ECMA-426.
- Acessibilidade (TDAH, autismo, deficiência intelectual) é requisito: mensagens ≤ 3 frases,
  linguagem simples, sugestão de correção, comportamento determinístico.
- A IA sugere; o humano decide. Nunca instalar requisitos sem confirmação explícita.

## Convenções
- Extensão `.ptg`; CLI `ptg` (`novo` | `executar` | `compilar` | `verificar` | `observar` | `traduzir`); config `portugues.toml`.
- Idioma por arquivo na 1ª linha: `idioma português` | `language english` | `idioma español` (padrão: PT).
- Palavras-chave aceitas com e sem acento; identificadores do usuário: NFC + `XID_Start`/`XID_Continue`.
- Destino por sufixo: `*.web.ptg` → `gerado/web/`, `*.backend.ptg` (ou sem sufixo) → `gerado/backend/` (sobrescrevível em `portugues.toml`).
- Diagnósticos: códigos estáveis `PTG-0xxx` (léxico), `01xx` sintaxe, `02xx` tipos, `03xx` escopo,
  `04xx` tradução, `09xx` ambiente; catálogo em `especificacao/diagnosticos.md` — adicionar o código lá antes de usá-lo.
- Núcleo `compilador/` sem I/O; efeitos externos em `terminal/` atrás de traits (Adapter).
- Compilar nunca executa código do usuário.
- Nova palavra-chave exige grafias PT/EN/ES + teste de equivalência + atualização de `especificacao/lexico.md`.
- Fontes secundárias (GitHub, Stack Overflow): exigir URL, data, licença (ex.: atribuição) e teste antes de virar regra ou template. Nunca raspar em massa nem copiar código às cegas.
- Compilador roda sem GPU e sem LLM; assistente LLM local é opcional, sob demanda (RAG, não fine-tuning), sem travar o computador.
- `prototipo-v0.6/` é legado (gerador regex/templates); não evoluir, só consultar. `Portugol-Studio` excluído (LGPL/GPL).

## Validação (rodar antes de declarar pronto)
1. `cargo fmt --all -- --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo test --workspace` (inclui golden, equivalência PT/EN/ES, tradução ida-e-volta, fuzz)
4. `cargo run -p terminal --bin ptg -- executar exemplos/ola.ptg`

## Fontes
Toda decisão técnica cita `especificacao/fontes.md` com status ✅ verificado / ⚠️ reverificar /
❌ NÃO CONFIRMADO. Páginas com CAPTCHA/anti-bot: registrar como bloqueadas, nunca contornar.
