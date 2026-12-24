# Protótipo v0.6 (legado de referência)

Esta pasta preserva o protótipo `Portugues-0.6.zip` apenas como referência histórica (substituindo `prototipo-v0.5/`).
O compilador real em Rust fica em `compilador/`, `terminal/` e `pacote-npm/` na raiz do repositório.

## Exclusões aplicadas
- `referencias/Portugol-Studio/` (265 arquivos) **não** foi importada por licença LGPL v3 / selo GPL (veja `FONTES.md`).
- Os arquivos de IDE/laboratório próprios (`inicio.html`, `index.html` e `amostra/desktop/`) também foram removidos a pedido do usuário (mantendo apenas a linguagem e referências).
- Por causa dessas exclusões, os hashes correspondentes em `SHA256SUMS.txt` não conferem mais.

## O que é este legado
`motor.js` + `nativos.js` formam um gerador de templates por expressões regulares (com destinos C/C++/Java/C#/Fortran/COBOL/Assembly, scripts ML em `ia/`, notebooks em `colab/` e docs em `cloud/`), não um compilador tipado com lexer/parser/AST.

---

# Legacy v0.6 prototype (reference only)

This folder preserves `Portugues-0.6.zip` for historical reference only (replacing `prototipo-v0.5/`).
`referencias/Portugol-Studio/` was excluded due to LGPL v3 / GPL licensing, so matching entries in `SHA256SUMS.txt` no longer verify. The real Rust compiler lives in `compilador/`, `terminal/`, and `pacote-npm/`.
