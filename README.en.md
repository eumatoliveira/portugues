# Português — Programming Language (MVP v0.3)

A statically typed programming language featuring a **controlled natural-language surface** in **Portuguese**, **English**, and **Spanish**, compiled by a pure **Rust** core into deterministic **JavaScript ES Modules** (`.mjs`) with origin comments and ECMA-426 source maps.

> [Leia em Português → README.md](./README.md)

## Design Principles

- **Single source of truth (`.ptg`):** every generated JS statement carries `// file.ptg:LINE │ original text` plus an ECMA-426 `.mjs.map`.
- **Cognitive accessibility:** explicit `{}` blocks, one idea per line, accent-insensitive keywords, concise `PTG-XXXX` diagnostics with actionable hints.
- **CPU-only offline compiler:** requires no GPU or LLM. Optional local RAG assistant is planned for v0.6+.
- **Pure core + Adapters:** `compilador/` performs zero I/O; external effects live in `terminal/`.

## Commands

```powershell
cargo run -p terminal --bin ptg -- executar exemplos/ola.ptg
cargo run -p terminal --bin ptg -- compilar exemplos/projeto
cargo run -p terminal --bin ptg -- observar exemplos/projeto
cargo run -p terminal --bin ptg -- verificar exemplos/erro_tipo.ptg --formato json
cargo run -p terminal --bin ptg -- traduzir exemplos/ola.ptg --para es
```

See [`especificacao/OVERVIEW.en.md`](./especificacao/OVERVIEW.en.md) and [`documentacao/ROADMAP.en.md`](./documentacao/ROADMAP.en.md).

## License

Dual-licensed under `MIT OR Apache-2.0`.
