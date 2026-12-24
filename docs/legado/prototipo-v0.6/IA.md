# Aprendizado de máquina e redes neurais • Python 3.12

A instalação de IA é opcional. O gerador Node e a prévia do navegador não precisam de PyTorch. Não é preciso instalar Ollama nem ter GPU. Abra um terminal na raiz extraída do ZIP. Os exemplos usam dados locais do scikit-learn ou dados sintéticos. A primeira instalação das bibliotecas usa internet.

## Windows • PowerShell

~~~powershell
py -3.12 -m venv .venv
.\.venv\Scripts\python.exe -m pip install -r ia/requirements.txt
.\.venv\Scripts\python.exe -m pip install torch==2.8.0 --index-url https://download.pytorch.org/whl/cpu
.\.venv\Scripts\python.exe ia/exemplos/cnn.py
~~~

Para rodar apenas os modelos clássicos, omita a instalação de torch e use svm.py. No Linux use python3.12 e .venv/bin/python. As versões reproduzem o ensaio em CPU Linux. Antes de colocar em produção, revise atualizações e valide compatibilidade no seu ambiente.

## Da frase ao programa

Em um arquivo de texto chamado modelo.ptg escreva uma instrução da tabela. Rode node projeto.js modelo.ptg. O terminal mostra o caminho da nova pasta. Rode o src/treinar.py dela com o Python do ambiente virtual. Para fazer tudo pelo terminal com um exemplo pronto

~~~powershell
$pasta = node projeto.js ia/exemplos/cnn.ptg
.\.venv\Scripts\python.exe "$pasta\src\treinar.py"
~~~

O navegador exporta Python ou YAML. A extensão usa os comandos de geração descritos em INSTALACAO.md. Cada treino é um programa separado de uma linha. Não misture janela ou cálculos com a instrução. O código-fonte está em ia/modelos.js. Os treinos rodam somente quando você executa Python. Nenhum arquivo de pesos é salvo. Os resultados são JSON no terminal.

| Português | English | Arquivo em ia/exemplos |
|---|---|---|
| treinar regressão linear | train linear regression | linear.py |
| treinar regressão logística | train logistic regression | logistica.py |
| treinar árvore de decisão | train decision tree | arvore.py |
| treinar floresta aleatória | train random forest | floresta.py |
| treinar vizinhos mais próximos | train nearest neighbors | knn.py |
| treinar svm | train svm | svm.py |
| treinar agrupamento | train clustering | kmeans.py |
| treinar rede neural | train neural network | mlp.py |
| treinar rede convolucional | train convolutional network | cnn.py |

## Reproduzir e interpretar

Rode python ia/testar.py usando o ambiente configurado e Node no PATH. O script cria projetos temporários, compara o Python gerado com os exemplos, executa os nove treinos e verifica as métricas. O registro original está em ia/resultados.json. A semente é 42 e a divisão treino/teste é 80/20. Os números podem variar com plataforma e versão. Não há validação cruzada, ajuste de hiperparâmetros, importação automática de CSV ou serviço de inferência.

- Classificação usa load_digits. O F1 macro atribui o mesmo peso a cada dígito. As redes usam 12 épocas na CPU. Os resultados são de um único particionamento.
- Regressão linear usa make_regression. MAE mede o erro absoluto médio na unidade do alvo sintético e R² mede ajuste relativo à média.
- K-means usa make_blobs com quatro grupos. A silhueta mede separação e coesão sem usar os rótulos no treino.

## Documentação oficial

- https://docs.pytorch.org/tutorials/beginner/basics/quickstart_tutorial.html
- https://pytorch.org/get-started/locally/
- https://scikit-learn.org/stable/common_pitfalls.html
- https://scikit-learn.org/stable/modules/generated/sklearn.datasets.load_digits.html
