# Google Colab e aprendizado de máquina

## Sem instalar IA no computador

Extraia o ZIP e abra https://colab.research.google.com . Use Arquivo, Fazer upload de notebook e selecione colab/Portugues.ipynb. Escolha uma sessão Python com CPU. Leia as células antes de executar. O motor e os geradores estão incluídos no notebook, sem depender de uma montagem do Drive ou de outro ZIP.

Execute as células em ordem. Em frase, troque treinar rede convolucional por train random forest ou imprimir 2 mais 3. Confira o código Python gerado. A célula seguinte executa o programa e a última oferece o download do arquivo em uma sessão Colab. A sessão é temporária. Salve o que quiser preservar.

## Requisitos e privacidade

A primeira célula tenta instalar bibliotecas ausentes na sessão. Ela usa o Node disponível ou instala nodejs-wheel por pip. O Colab depende de uma conta, conectividade, cotas e ambiente de terceiros. Use dados de demonstração. Nenhuma credencial de produção é necessária.

## Alteração de modelo

Leia IA.md e abra ia/modelos.js. Cada linha do catálogo liga um identificador aos dois idiomas. Para adaptar um modelo, copie primeiro o exemplo Python para um laboratório separado. Confira a entrada, a métrica e a divisão treino/teste. Atualize o gerador e o par .ptg e .py. Rode npm test e o arquivo ia/testar.py com as bibliotecas instaladas. Atualize a contagem de modelos esperada se adicionar algoritmos. Para manter o notebook em sincronia, execute python scripts/colab.py na raiz com nbformat instalado.

O notebook é específico para Python e IA. Não instala Docker, WSL, SDKs corporativos ou compiladores de outras plataformas.
