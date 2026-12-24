# 04 — Multilíngue e Tradução (`PT ↔ EN ↔ ES`)

Cada arquivo declara seu idioma na 1ª linha:
- `idioma português` (padrão, entrada `principal()`)
- `language english` (entrada `main()`)
- `idioma español` (entrada `principal()`)

## Traduzir preservando comentários e formatação
```powershell
ptg traduzir arquivo.ptg --para es
ptg traduzir arquivo.ptg --para en --escrever
```
Se um identificador do usuário colidir com palavra reservada do idioma de destino (ex.: `y` de PT para ES), o compilador bloqueia com `PTG-0401`.
