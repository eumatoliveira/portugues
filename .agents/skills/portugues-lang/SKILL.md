---
name: portugues-lang
description: >-
  Use this skill when working on the Português programming language repository
  (.ptg files, the Rust compiler `ptg`, the panel, the VS Code extension, its specification, diagnostics PTG-XXXX,
  multilingual PT/EN/ES keywords, JS code generation or the legacy v0.6 prototype).
---

# Português — convenções do projeto

## Visão (não negociável)
- Frontend = linguagem natural controlada (Português, English, Español); backend = código real gerado.
- `.ptg` é a única fonte da verdade. Código gerado nunca é editado à mão; cada instrução gerada leva
  `// arquivo.ptg:LINHA │ texto original` + source map ECMA-426.
- Acessibilidade (TDAH, autismo, deficiência intelectual, esquecimento) é requisito: mensagens ≤ 3 frases,
  linguagem simples, sugestão de correção, comportamento determinístico.
- A IA sugere; o humano decide. Nunca instalar requisitos sem confirmação explícita.

## Convenções
- Sintaxe mínima: blocos por recuo, itens separados por espaço, sem `{ } , ; :` nem tipos. Não acrescentar símbolos.
- `nome = valor` cria o nome; chamadas sem parênteses no começo da linha e depois de `=`, `retorne`, `em` (`comandos.rs`). A escrita antiga (`variável`, `constante`, parênteses) continua aceita e testada.
- A pessoa escreve em português; `output/<projeto>/interno` recebe a forma interna em inglês (`traducao::interno`), só de saída.
- IA: `modelos/ia.mjs` (treino, sem pacotes, semente fixa) e `modelos/ia-servicos.mjs` (arquivos e perguntas) e `modelos/ia-conexao.mjs` (escolha da IA). Padrão: nada sai do computador; só sai com `IA_SERVICO`. Programas de assinatura rodam sem ferramentas. Nunca usar o login do Claude Pro ou Max. O acerto usa sempre linhas fora do treino.
- Extensão `.ptg`; CLI `ptg` (`novo` | `executar` | `compilar` | `verificar` | `observar` | `traduzir` | `painel`); config `portugues.toml`.
- Idioma por arquivo na 1ª linha: `idioma português` | `language english` | `idioma español` (padrão: PT).
- Palavras-chave aceitas com e sem acento; identificadores do usuário: NFC + `XID_Start`/`XID_Continue`.
- Destino pelo final do nome: `.ptg`, `.web.ptg`, `.api.ptg`, `.webhook.ptg`, `.mcp.ptg` (ou `[destinos]` em `portugues.toml`). Tudo sai em `output/<projeto>/`.
- Diagnósticos: códigos estáveis `PTG-0xxx` (léxico), `01xx` sintaxe, `02xx` tipos, `03xx` escopo,
  `04xx` tradução, `05xx` execução, `09xx` ambiente; catálogo em `docs/especificacao/diagnosticos.md` — adicionar o código lá antes de usá-lo.
- `crates/compilador` sem I/O; arquivos e processos em `crates/terminal`; painel em `pacotes/npm/painel` (só `127.0.0.1`, com chave).
- Mac, Linux e Windows são iguais em importância: nada pode depender só de um. `programas.yml` compila e confere o pacote dos três.
- Compilar nunca executa código do usuário.
- Nova palavra-chave exige grafias PT/EN/ES + teste de equivalência + atualização de `docs/especificacao/lexico.md` e de `pacotes/vscode/gerar-extensao.cjs`.
- Fontes secundárias (GitHub, Stack Overflow): exigir URL, data, licença (ex.: atribuição) e teste antes de virar regra ou template. Nunca raspar em massa nem copiar código às cegas.
- Compilador roda sem GPU e sem LLM; assistente LLM local é opcional, sob demanda (RAG, não fine-tuning), sem travar o computador.
- `docs/legado/prototipo-v0.6/` é legado (gerador regex/templates); não evoluir, só consultar. `Portugol-Studio` excluído (LGPL/GPL).

## Validação (rodar antes de declarar pronto)
1. `cargo fmt --all -- --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo test --workspace` (casos em `crates/terminal/tests/casos`, tradução, servidor, MCP, fuzz)
4. `cargo run -p terminal --bin ptg -- executar docs/exemplos/ola.ptg`
5. `node pacotes/npm/testes/painel.mjs`

## Site de documentação e publicação
- Repositório oficial: `https://github.com/eumatoliveira/portugues` (público).
- Site de documentação: `docs/site/` (HTML/CSS/JS estático puro, sem dependências npm, deploy na Vercel em `portugues-docs` -> `https://portugues-docs.vercel.app`).
- Identidade visual do site: fundo branco, verde Brasil (`#0B6E3A` com texto branco) e amarelo (`#F5C400` / `#FEF9DC` sempre com texto preto `#111827`), respeitando contraste WCAG AA.
- Proibido adicionar playground executável no navegador no site de documentação.
- Sempre que novos comandos, palavras-chave ou códigos `PTG-XXXX` forem adicionados, atualizar `docs/site/` junto com `docs/guia.md` e `docs/especificacao/`.

## Fontes
Toda decisão técnica cita `docs/especificacao/fontes.md` com status ✅ verificado / ⚠️ reverificar /
❌ NÃO CONFIRMADO. Páginas com CAPTCHA/anti-bot: registrar como bloqueadas, nunca contornar.
