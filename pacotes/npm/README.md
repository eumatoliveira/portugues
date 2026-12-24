# Comando `ptg`

Instala o compilador e o painel da linguagem Português. Precisa do Node.js 22.13 ou mais novo.

Na pasta do projeto:

```powershell
npm install -g ./pacotes/npm
```

Para conferir:

```powershell
ptg versao
```

## Sistemas

O pacote `portugues-lang.tgz`, feito em `.github/workflows/programas.yml`, traz o programa de cada sistema: Linux e Mac (x64 e ARM) e Windows x64.

Nesta pasta do Git só há o programa de Linux x64. Nos outros sistemas, compile com `cargo build --release -p terminal`. No Windows, sem compilar, o `ptg` usa o WSL com Ubuntu.

## Painel

`ptg painel` abre <http://127.0.0.1:4170>. Ele só responde ao próprio computador. As preferências ficam em `~/.portugues/painel.json`.

Para remover: `npm uninstall -g portugues-lang`.
