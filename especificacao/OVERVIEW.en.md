# Português v0.0.1 Specification (English Overview)

The primary specification is in Portuguese (Brazil) inside this folder:

- [`lexico.md`](./lexico.md): UTF-8 multilingual lexer (per-file `idioma português` / `language english` / `idioma español`), accent-insensitive keywords, NFC + UAX #31 identifiers, UTS #39 confusable/mixed-script warnings.
- [`gramatica.ebnf`](./gramatica.ebnf): formal EBNF grammar for the brace-delimited (`{ }`) MVP subset.
- [`tipos.md`](./tipos.md): static, strong, inferred type system (`Inteiro`, `Real`, `Texto`, `Lógico`, `Lista<T>`, `Vazio`). Division `/` always yields `Real`; lists are 0-based; `Inteiro` literals checked against IEEE-754 53-bit safe integer bounds.
- [`semantica.md`](./semantica.md): single source of truth (`.ptg` → `gerado/<destino>/`), origin comments on every statement, ECMA-426 source maps, deterministic codegen, safe escaping of JS reserved words.
- [`diagnosticos.md`](./diagnosticos.md): stable `PTG-XXXX` diagnostic catalog (`00xx` lex, `01xx` syntax, `02xx` types, `03xx` scope, `04xx` translation, `09xx` environment).
- [`acessibilidade.md`](./acessibilidade.md): cognitive accessibility principles (short messages, plain words, one idea per line, deterministic behavior).
- [`fontes.md`](./fontes.md): verified official sources with explicit ✅ / ⚠️ / ❌ status.
