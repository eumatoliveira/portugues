# Português Language Roadmap

> [Leia em Português → ROADMAP.md](./ROADMAP.md)

| Version | Status | Deliverables |
|---|---|---|
| v0.0.1 | ✅ Done (spec) | Formal EBNF, PT/EN/ES lexicon, types, semantics, `PTG-XXXX` diagnostics, accessibility guide |
| v0.1–v0.3 | ✅ Implemented | Pure Rust compiler (`compilador/` + `terminal/`), `.mjs` codegen with origin comments + ECMA-426 source maps, `backend`/`web` targets, `ptg observar`, `ptg traduzir` |
| v0.4 | Planned | Standard library (text, math, files), 64-bit `Integer`, expression interpolation |
| v0.5 | Planned | Modules/imports, `Result`/`match`, Node HTTP, npm-style `ptg pacote adicionar`, Standard Webhooks + OpenAPI 3.1 templates, declarative PostgreSQL table DSL (parameterized queries) |
| v0.6 | Planned | LSP + VS Code extension, MCP server (`rmcp`), curated `conhecimento/` RAG base + optional local quantized LLM (VRAM ❌ UNCONFIRMED — measure on target hardware) |
| v0.7 | Planned | `ptg ambiente` — `rustup`-style consent-based toolchain manager |
| v0.8 | Planned | `ia/modelos` — port the 9 legacy ML scripts from `prototipo-v0.5/ia/` as a library |
| v0.9 | Planned | React declarative components, full PostgreSQL driver |
| v1.x | Planned | WebAssembly backend; Python and R adapters |
| v2.x | Planned | Native LLVM backend; NVIDIA GPU via LLVM NVPTX (`✅ verified`) |
| v3.x | Planned | COBOL via GnuCOBOL (`❌ UNCONFIRMED — anti-bot blocked`), mainframe via REST / IBM z/OS Connect (`⚠️ re-verify`) |
