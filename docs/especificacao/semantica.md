# Como o código funciona

## Nomes

- `nome = valor` cria o nome, se ele ainda não existe. Ele vale em toda a função ou em todo o arquivo, mesmo depois do bloco.
- Dentro de uma função, mudar um nome que já existe fora muda o de fora.
- Usar um nome que ainda não recebeu valor dá `PTG-0301` antes de rodar. Se depende do caminho, dá `PTG-0515` ao rodar.
- Criar um nome muito parecido com outro, sem usar, gera o aviso `PTG-0305`.
- `variável` e `constante` são opcionais e criam o nome só dentro do bloco. Criar duas vezes no mesmo bloco gera `PTG-0303`.
- Funções podem ser usadas antes da linha em que foram escritas.

## Começo

As linhas fora de funções rodam em ordem. Depois, se existir, roda `principal()` (`main()` em inglês).

## Chamadas sem parênteses

- Valem no começo da linha e depois de `=`, `retorne` e `em`. Os valores vão até o fim da linha.
- Uma função dentro da outra fica com o resto da linha: `escreva dobro 3` é `escreva(dobro(3))`.
- Uma função passada pelo nome, sem valores, continua sendo um nome: `botão "Somar" somar`.

## Repetições

- `repita n vezes` calcula `n` uma vez. Ele precisa ser inteiro.
- `para n em a até b` inclui `a` e `b`. Os dois são calculados uma vez, no começo. Se `a` é maior que `b`, nada roda.
- `para item em lista` percorre a lista na ordem.

## Esperar respostas

`leia`, `abra`, `pergunte` e `encontre` esperam a resposta. Uma função que usa uma delas também espera, sem nenhuma palavra extra.

## Aprendizado

- A última coluna é a resposta. Textos e lógicos usam uma floresta de 60 árvores (Gini). Números usam mínimos quadrados ou floresta: vence a de menor erro em 5 partes do treino.
- Com menos de 30 linhas, é uma árvore só.
- Colunas de texto viram uma coluna 0/1 por opção (até 50). Um valor vazio usa a média. Linhas sem resposta são ignoradas.
- `acerto` separa 1 linha em cada 5, treina com as outras e mede só nas separadas. Para números, é R² × 100, com mínimo 0. Depois, o modelo treina com todas as linhas.
- O sorteio tem semente fixa: os mesmos dados dão o mesmo modelo.
- Uma floresta não prevê números acima ou abaixo dos que viu.

## Forma interna

- `output/<projeto>/interno` tem cada programa em inglês, com todos os parênteses. Os testes conferem que ele dá o mesmo resultado.
- É só saída: o compilador nunca lê essa pasta.

## Código gerado

- O `.ptg` é a fonte. O JavaScript em `output/` é refeito a cada compilação.
- Cada instrução leva um comentário com o arquivo, a linha e o código original, além do mapa ECMA-426.
- O mesmo `.ptg` gera sempre os mesmos bytes.
- Compilar nunca roda o código da pessoa.
- Um arquivo com erro mantém a última versão que funcionou.
- Só os arquivos listados em `.ptg-gerados` são apagados quando a fonte some.
- `package.json`, `.gitignore`, `.dockerignore`, `.env.example`, `Dockerfile` e `compose.yaml` são criados uma vez e depois são da pessoa.

## Servidor gerado

- Responde só no próprio computador. No Docker, a porta também é publicada só para `127.0.0.1`.
- A API aceita só `POST` com JSON de até 1 MB.
- O webhook exige `WEBHOOK_SEGREDO` e assinatura HMAC-SHA256. Sem o segredo, recusa tudo.
- A API não tem login. Coloque uma proteção antes de publicar na internet.
