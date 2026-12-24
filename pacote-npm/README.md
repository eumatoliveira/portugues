# `portugues-lang` (pacote npm do compilador `ptg`)

Pacote npm leve (zero dependências externas) que instala o comando global `ptg` para usar diretamente no terminal do **VS Code** ou PowerShell/bash.

## Instalação local (offline, direto desta pasta)

```powershell
npm install -g .\pacote-npm
```

Depois, em qualquer pasta (inclusive no terminal integrado do VS Code):

```powershell
ptg versao
ptg executar exemplos/ola.ptg
ptg verificar exemplos/erro_tipo.ptg
ptg traduzir exemplos/ola.ptg --para es
ptg compilar exemplos/projeto
ptg observar exemplos/projeto
```

## Como funciona no Windows e Linux
- Em Linux/WSL, executa o binário nativo embutido `native/linux-x64/ptg`.
- No Windows, usa `native/win32-x64/ptg.exe` se presente; caso contrário, executa automaticamente `native/linux-x64/ptg` via **WSL** sem precisar compilar nada na hora.

## Publicação futura no npmjs.com
Antes de publicar (`npm publish`), confira se o nome `portugues-lang` está disponível e faça `npm login` com sua conta.
