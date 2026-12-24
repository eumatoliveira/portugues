# Português 0.6 • comece aqui

Extraia o ZIP. Abra inicio.html para consultar o manual ou o editor. O núcleo usa Node 22+ e npm. As dependências grandes são instaladas sob demanda. Nenhum comando publica ou compra recursos por conta própria.

- Windows: execute INSTALAR.cmd. Depois use npm.cmd start.
- WSL ou Linux Ubuntu: bash scripts/linux.sh base e depois source scripts/ativar.sh e npm start.
- Google Colab: envie colab/Portugues.ipynb ao Colab.
- Para estudar o código abra docs/03-CODIGO.md. Para compilar use docs/04-NATIVOS.md.
- O pacote .tgz está ao lado da pasta Portugues no ZIP. Instalação local descrita no primeiro guia.

    npm test
    npm run executar
    npm run novo -- meu-app
    npm run compilar -- inteiros.ptg c

O menu inclui manuais, projetos de exemplo e referências. A versão 0.6 é experimental. Os guias 01 a 18 na pasta documentos descrevem a base anterior. Para recursos novos consulte os guias em docs e o manual 0.6.

Extraia o ZIP inteiro. Para testar sem instalação, abra index.html no navegador. Para programar com autocomplete, abra a pasta que contém package.json no VS Code e pressione F5. Consulte INSTALACAO.md.

## Primeira experiência

Digite no arquivo exemplo.ptg

    1+1
    repita 3 vezes
    imprimir resultado

A prévia calcula três vezes o valor 2. A impressão acontece uma vez. Se quiser imprimir três vezes, escreva apenas “repita 3 vezes imprimir 1 mais 1”. A repetição indica quantidade total, não soma acumulada.

Em inglês, experimente english.ptg. A primeira linha language english escolhe as sugestões em inglês para contas simbólicas. As palavras nos dois idiomas são aceitas sem configurar o sistema. A interface e os erros permanecem em português.

## Mapa

- INSTALACAO.md contém pré-requisitos e comandos para Windows.
- LINGUAGEM.md define regras, exemplos e limites.
- ARQUITETURA.md descreve a geração e o papel dos documentos.
- SEGURANCA.md registra riscos e controles.
- FONTES.md separa referências, código e licenças.
- TESTES.md e ROADMAP.md registram validação e trabalho pendente.
- documentos contém 18 guias em PDF. referencias contém materiais externos.
- amostra contém uma saída desktop pronta para inspeção.

O laboratório HTML gera arquivos individuais. O gerador de pasta e o comando de janela estão disponíveis pela extensão ou terminal. Nenhum modelo, SDK ou instalador binário foi embutido.
