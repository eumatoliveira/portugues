# Primeiro programa em cinco minutos

## 1. Escolha onde trabalhar

Extraia todo o ZIP. Abra a pasta Portugues. Para explorar sem instalação, abra inicio.html. Para trabalhar pelo terminal no Windows, execute INSTALAR.cmd. Ele busca Node.js e npm no PATH e oferece a instalação via WinGet se necessário. Com Node 22 ou superior, o núcleo roda sem downloads adicionais. Recomendamos Node 24 LTS. Na raiz, use npm.cmd no PowerShell se a execução de npm.ps1 estiver bloqueada.

    npm ci --ignore-scripts --offline
    npm test
    npm start

Abra o endereço 127.0.0.1 mostrado no terminal. A porta muda a cada início. Use Ctrl+C para encerrar. O servidor permite apenas leitura dos arquivos cadastrados. Edite os fontes no VS Code. O laboratório salva alterações em downloads, sem alterar o arquivo original.

## 2. Modifique a fonte

Em principal.ptg, escreva estas duas linhas e salve em UTF-8.

    1 mais 1
    imprimir resultado

Execute npm run executar. A saída é 2. Troque a primeira linha por 12 vezes 3, salve e confira 36. A prévia do terminal mostra valores calculados se não houver impressão. No código exportado, somente imprimir gera saída. Para reproduzir em inglês, use 12 times 3 e print result.

## 3. Crie uma cópia de trabalho

    npm run novo -- meu-app
    cd meu-app
    npm run verificar
    npm run gerar
    npm start

O comando novo cria uma pasta autocontida com documentação, exemplos e motor. Ele recusa destinos existentes. A pasta gerados recebe uma versão nova a cada geração. Edite principal.ptg e regenere para manter os destinos coerentes. A cópia inicial não inclui os arquivos externos volumosos do diretório referencias.

## 4. Instale o pacote local em outro projeto

Na pasta com o arquivo .tgz, dentro de um projeto npm seu, instale o arquivo transportado no ZIP. Não há publicação no registro npm.

    npm install --offline --ignore-scripts ./portugues-local-0.6.0.tgz
    npm exec --offline -- ptg novo meu-app
    npm exec --offline -- ptg executar meu-app/principal.ptg

O módulo também expõe compile, evaluate, generate e normalize via require('portugues-local'). O caminho portugues-local/projeto expõe build e save. A extensão do VS Code usa extension.js no modo F5, na pasta de fontes.
