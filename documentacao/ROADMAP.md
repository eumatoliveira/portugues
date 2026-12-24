# Roadmap da linguagem Português

> [Read in English → ROADMAP.en.md](./ROADMAP.en.md)

Este roadmap separa o que **já existe neste MVP (v0.1–v0.3)** do que ainda é **planejado**, com status explícito das fontes técnicas em [`especificacao/fontes.md`](../especificacao/fontes.md).

| Versão | Status | Entregas |
|---|---|---|
| v0.0.1 | ✅ Concluído (docs) | Especificação formal EBNF, léxico PT/EN/ES, tipos, semântica, diagnósticos `PTG-XXXX`, acessibilidade |
| v0.1–v0.3 | ✅ Implementado | Compilador Rust (`compilador/` + `terminal/`), JS `.mjs` com comentários de origem + ECMA-426, destinos `backend`/`web`, `ptg observar`, `ptg traduzir` |
| v0.4 | Planejado | Biblioteca padrão (texto, matemática, arquivos), `Inteiro` 64 bits (`BigInt`), interpolação com expressões |
| v0.5 | Planejado | Módulos/imports, `Resultado`/`escolha`, Node HTTP, pacotes estilo npm (`ptg pacote adicionar`), templates de webhooks (Standard Webhooks) + OpenAPI 3.1, DSL declarativa de tabelas para PostgreSQL (consultas parametrizadas) |
| v0.6 | Planejado | LSP + extensão VS Code, servidor MCP (`rmcp`), base de conhecimento `conhecimento/` (docs oficiais, boas práticas, regras de negócio, refs curadas de GitHub/Stack Overflow) + assistente LLM local quantizado/RAG opcional (`qwen2.5-coder` / `multilingual-e5-small` / `bge-m3`; VRAM real ❌ NÃO CONFIRMADO) |
| v0.7 | Planejado | `ptg ambiente` — gerenciador de toolchains estilo `rustup` (detecta o que falta, **exibe e pede confirmação** antes de instalar) |
| v0.8 | Planejado | `ia/modelos` — porta dos 9 algoritmos do legado `prototipo-v0.5/ia/` como biblioteca |
| v0.9 | Planejado | React (componentes declarativos), PostgreSQL completo (migrations, transações) |
| v1.x | Planejado | Backend WebAssembly; adaptadores Python e R |
| v2.x | Planejado | Backend nativo LLVM; GPU NVIDIA via LLVM NVPTX (`nvptx64-nvidia-cuda`, `ptx_kernel` — ✅ verificado) |
| v3.x | Planejado | COBOL via GnuCOBOL (❌ NÃO CONFIRMADO — bloqueado por anti-bot); mainframe via APIs REST / IBM z/OS Connect (⚠️ reverificar) |
