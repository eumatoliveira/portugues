# 05 — Destinos `web` e `backend`

- `*.web.ptg` → gera `gerado/web/index.html` + `.mjs` + `.mjs.map` (ECMA-426).
- `*.backend.ptg` (ou `*.ptg`) → gera `gerado/backend/*.mjs` + `.mjs.map` para Node.js.
- `portugues.toml` permite sobrescrever o destino por arquivo na seção `[destinos]`.

```powershell
ptg compilar .
ptg observar .
```
No modo `observar`, ao salvar um arquivo `.ptg`, apenas o destino alterado é recompilado.
