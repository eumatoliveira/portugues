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

- **Linux x64:** usa o programa em `native/linux-x64`.
- **Windows:** usa o mesmo programa pelo WSL com Ubuntu. O painel roda direto no Windows.
- **Outros:** compile com `cargo build --release -p terminal`.

## Painel

`ptg painel` abre <http://127.0.0.1:4170>. Ele só responde ao próprio computador. As preferências ficam em `~/.portugues/painel.json`.

Para remover: `npm uninstall -g portugues-lang`.
