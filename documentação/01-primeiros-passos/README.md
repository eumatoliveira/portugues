# 01 — Primeiros Passos

## Instalar o comando `ptg`
```powershell
cd "C:\Users\mathe\Downloads\Português-pyrucr"
npm install -g .\pacote-npm
ptg versao
```

## Criar um projeto completo
```powershell
ptg novo meu-app
cd meu-app
ptg executar api.backend.ptg
```

- `ptg ajuda` mostra todos os comandos e aliases PT/EN/ES.
- O arquivo `.ptg` é sempre a fonte da verdade; nunca edite os arquivos em `gerado/`.
