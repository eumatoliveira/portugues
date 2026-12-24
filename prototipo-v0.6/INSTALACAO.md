Consulte docs/01-INICIO.md e docs/02-AMBIENTES.md para a versão 0.6.

# Instalação local • Windows e PowerShell

1. Extraia tudo em uma pasta curta, por exemplo C:\PTG. Abra a pasta com package.json. Abra o terminal nessa pasta.
2. Para a linha de comando instale Node.js LTS, preferencialmente 24, de https://nodejs.org/en/download . Reinicie o terminal. O núcleo não exige npm install.
3. Para autocomplete use Visual Studio Code desktop 1.95 ou posterior de https://code.visualstudio.com/download . Visual Studio completo não carrega esta extensão.
4. Verifique e gere o projeto.

~~~powershell
node --version
node testes.js
node projeto.js exemplo.ptg
~~~

O último comando mostra uma nova pasta gerados/ptg-XXXXXX. Abra um terminal nessa pasta e rode

~~~powershell
node testes/programa.test.cjs
node src/logica/programa.cjs
~~~

A saída esperada é 2 e 9 em linhas separadas. Volte à pasta inicial para os exemplos seguintes.

## Editor

Use Arquivo > Abrir Pasta, selecione a raiz do projeto, revise o código e pressione F5. Na janela de desenvolvimento da extensão, abra exemplo.ptg. Digite 1+1 em uma linha nova e espere 450 ms. Ctrl+Espaço solicita as sugestões manualmente. Escape continua sem inserir nada. Pressione Ctrl+Shift+P e procure Português. Inspecionar arquivos em memória mostra a prévia. Gerar projeto em nova pasta salva uma cópia separada. Gerar arquivo exporta um destino. Abrir guia da linha abre um PDF local. Não é necessário publicar a extensão. Feche a segunda janela para encerrar.

## IA opcional

Instale https://ollama.com/download/windows e abra o Ollama. Verifique a licença do modelo antes do uso. Para instalar o modelo uma vez, rode

~~~powershell
ollama pull qwen2.5-coder:0.5b
ollama list
~~~

Em um arquivo .ptg com apenas a linha 1 maiss 1, use Português > Sugerir correção com Ollama. Revise antes de aplicar. Se a API local não responder, confira o aplicativo e a porta 11434. Não há envio para provedor externo pelo motor. O download inicial depende da internet. O modelo pode errar.

## Desktop opcional

Na raiz rode node projeto.js desktop.ptg. Entre na subpasta desktop da pasta recém-gerada. Abra index.html para ver a página estática. Para iniciar a janela real, revise a versão disponível no npm e rode apenas nessa subpasta

~~~powershell
npm.cmd install --save-dev --save-exact electron
npm.cmd start
~~~

A instalação baixa binários. Guarde o package-lock.json. A tela é uma fotografia da saída na geração. Para atualizar, gere outra pasta.

## Destinos opcionais

Use os comandos abaixo na pasta gerada. Instale apenas os ambientes necessários pelos links oficiais. Verifique a versão após instalar.

| Destino | Instalação | Comando |
|---|---|---|
| JavaScript | https://nodejs.org/en/download | node destinos/backend.js se exportado individualmente, ou node src/logica/programa.cjs |
| TypeScript | Node 24 para o subconjunto emitido | node destinos/backend.ts |
| Python 3 | https://www.python.org/downloads/windows/ | py destinos/backend.py |
| Java JDK 21 | https://adoptium.net/temurin/releases/ | java destinos/Programa.java |
| R | https://cran.r-project.org/bin/windows/base/ | Rscript destinos/backend.R |
| C++17 | https://code.visualstudio.com/docs/cpp/config-mingw | g++ -std=c++17 destinos/backend.cpp -o programa.exe e depois .\programa.exe |
| Docker | https://docs.docker.com/desktop/setup/install/windows-install/ | docker build -t ptg-local . e depois docker run --rm --network none ptg-local |

Para conferir tipos instale TypeScript em ambiente de desenvolvimento dedicado e execute tsc --noEmit destinos/backend.ts. Execução pelo Node não substitui a verificação de tipos. Docker Desktop é opcional e tem termos próprios.
