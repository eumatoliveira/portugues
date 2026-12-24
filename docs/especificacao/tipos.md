# Valores e tipos

Ninguém escreve tipos. O compilador descobre o que consegue e avisa antes de rodar. O resto é conferido durante a execução, com a linha do erro.

| Tipo | Exemplo | Em JavaScript |
|---|---|---|
| Número | `7`, `8.5` | `number` |
| Texto | `"Olá"` | `string` |
| Lógico | `verdadeiro`, `falso` | `boolean` |
| Lista | `[1 "a" verdadeiro]` | `Array` |
| Modelo | `treine dados` | `object` |

## Regras

- `+`, `-`, `*`, `/` e `%` usam dois números. `+` também junta dois textos.
- O resultado é arredondado para 15 algarismos. Por isso, `0.1 + 0.2 == 0.3` é verdadeiro.
- Um resultado acima de 2^53 gera `PTG-0503`.
- `<`, `<=`, `>`, `>=` comparam dois números.
- `==` e `!=` comparam dois valores do mesmo tipo. Em `se` e `enquanto`, `=` é o mesmo que `==`. Listas são iguais quando os itens são iguais.
- `e`, `ou`, `não`, `se` e `enquanto` exigem lógico. `0` e `""` não valem como falso.
- Uma variável pode receber um valor de outro tipo.
- A posição de uma lista é um número inteiro que começa em 0.

## Funções prontas

| Português | English | Español | O que faz |
|---|---|---|---|
| `escreva(valor)` | `print` | `escribe` | Mostra um valor |
| `leia(pergunta)` | `read` | `lee` | Pergunta e devolve texto |
| `número(valor)` | `number` | `número` | Transforma em número |
| `texto(valor)` | `text` | `texto` | Transforma em texto |
| `tamanho(valor)` | `length` | `longitud` | Conta letras ou itens |
| `adicione(lista item)` | `add` | `agrega` | Põe um item no fim |
| `título(valor)` | `title` | `título` | Muda o título da página |
| `botão(nome função)` | `button` | `botón` | Cria um botão na página |
| `limpe()` | `clear` | `limpia` | Apaga as mensagens |
| `guarde(nome valor)` | `save` | `guarda` | Guarda um valor |
| `busque(nome inicial)` | `load` | `busca` | Lê um valor guardado |
| `abra(arquivo)` | `open` | `abre` | Abre uma tabela, um texto ou um conjunto público |
| `treine(tabela)` | `train` | `entrena` | Aprende com a tabela |
| `preveja(modelo linha)` | `predict` | `predice` | Prevê a resposta de uma linha nova |
| `acerto(modelo)` | `accuracy` | `acierto` | Nota de 0 a 100 |
| `agrupe(tabela grupos)` | `group` | `agrupa` | Número do grupo de cada linha |
| `trate(tabela)` | `clean` | `trata` | Limpa espaços, vazios e linhas repetidas |
| `complete(tabela coluna valor)` | `fill` | `completa` | Preenche os valores vazios |
| `filtre(tabela condição)` | `filter` | `filtra` | Fica só com algumas linhas |
| `escolha(tabela colunas)` | `choose` | `elige` | Fica só com algumas colunas |
| `inclua(tabela nome valores)` | `include` | `incluye` | Põe uma coluna |
| `ordene(tabela coluna sentido)` | `sort` | `ordena` | Muda a ordem das linhas |
| `junte(tabela tabela coluna)` | `join` | `une` | Une duas tabelas |
| `resuma(tabela coluna)` | `summarize` | `resume` | Descreve as colunas ou os grupos |
| `calcule(conta tabela coluna)` | `calculate` | `calcula` | Média, mediana, desvio, correlação e outras |
| `compare(tabela grupos valor)` | `compare` | `compara` | Compara a média de dois grupos |
| `mostre(tabela)` | `show` | `muestra` | Desenha a tabela |
| `exporte(nome tabela)` | `export` | `exporta` | Salva em CSV |
| `rode(arquivo valores)` | `run` | `ejecuta` | Usa um arquivo de Python ou R |
| `pergunte(pergunta textos)` | `ask` | `pregunta` | Conversa com um modelo de linguagem |
| `encontre(pergunta textos)` | `find` | `encuentra` | Até 3 textos parecidos |
