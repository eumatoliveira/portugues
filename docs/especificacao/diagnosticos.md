# Catálogo de diagnósticos (`PTG-XXXX`)

Todo diagnóstico possui código estável, severidade compatível com LSP (`Erro = 1`, `Aviso = 2`, `Info = 3`, `Dica = 4`), faixa (linha/coluna 1-based), mensagem curta em linguagem simples e sugestão de correção quando aplicável.

> Regra do projeto: **adicione o código neste catálogo antes de usá-lo no compilador.**

## Léxico (`PTG-00xx`)

| Código | Severidade | Significado |
|---|---|---|
| `PTG-0001` | Erro | Caractere inválido ou inesperado no código |
| `PTG-0002` | Erro | Texto (`"..."`) sem aspas de fechamento |
| `PTG-0003` | Erro | Sequência de escape inválida dentro de texto |
| `PTG-0004` | Erro | Comentário de bloco `/*` sem `*/` |
| `PTG-0005` | Erro | Número inválido ou acima de 2^53 |
| `PTG-0006` | Erro | Interpolação `{...}` inválida ou sem `}` |
| `PTG-0007` | Aviso | Identificador visualmente confundível com outro (UTS #39 `skeleton`) |
| `PTG-0008` | Aviso | Identificador mistura alfabetos diferentes (UTS #39) |
| `PTG-0009` | Erro | Diretiva de idioma desconhecida ou fora da primeira linha |
| `PTG-0010` | Erro | Símbolo que a linguagem não usa: `{`, `}`, `,`, `;`, `:` ou `->` |

## Sintaxe (`PTG-01xx`)

| Código | Severidade | Significado |
|---|---|---|
| `PTG-0101` | Erro | Palavra ou símbolo inesperado neste ponto |
| `PTG-0102` | Erro | Falta fechar `)` ou `]` |
| `PTG-0103` | Erro | Falta um nome (identificador) |
| `PTG-0105` | Erro | Falta uma expressão |
| `PTG-0106` | Erro | `pare` ou `continue` usado fora de um laço |
| `PTG-0107` | Erro | `retorne` usado fora de uma função |
| `PTG-0108` | Erro | Alvo de atribuição inválido (só variável ou item de lista) |
| `PTG-0109` | Erro | Falta um bloco com recuo depois de `função`, `se`, `para` ou `enquanto` |
| `PTG-0110` | Erro | Recuo no lugar errado ou diferente dos anteriores |
| `PTG-0111` | Erro | Código longo ou aninhado demais |

## Tipos (`PTG-02xx`)

| Código | Severidade | Significado |
|---|---|---|
| `PTG-0202` | Erro | Aqui precisa ser verdadeiro ou falso |
| `PTG-0203` | Erro | Operador não funciona com os tipos informados |
| `PTG-0204` | Erro | Quantidade incorreta de argumentos na chamada |
| `PTG-0205` | Erro | A função devolve um valor em um caminho e esquece em outro |
| `PTG-0206` | Erro | `para` precisa de `1 até 5` ou de uma lista |
| `PTG-0207` | Erro | `[posição]` só funciona em lista, com número inteiro |
| `PTG-0211` | Erro | Tentou chamar algo que não é uma função |
| `PTG-0212` | Erro | Usou o resultado de uma função que não devolve nada |
| `PTG-0213` | Erro | `botão` precisa do nome de uma função sem parâmetros |

## Escopo (`PTG-03xx`)

| Código | Severidade | Significado |
|---|---|---|
| `PTG-0301` | Erro | Nome usado antes de ser declarado |
| `PTG-0302` | Erro | Tentou mudar o valor de uma `constante` |
| `PTG-0303` | Erro | Nome já criado neste bloco, ou igual ao de uma função |
| `PTG-0304` | Erro | `principal` / `main` não pode ter parâmetros nem retorno |
| `PTG-0305` | Aviso | Nome novo, sem uso, muito parecido com outro |

## Tradução (`PTG-04xx`)

| Código | Severidade | Significado |
|---|---|---|
| `PTG-0401` | Erro | Um nome escolhido por você vira palavra reservada no idioma de destino |
| `PTG-0402` | Erro | Não foi possível traduzir porque há erros léxicos no arquivo |

## Execução (`PTG-05xx`)

Aparecem enquanto o programa roda, com o arquivo e a linha do `.ptg`.

| Código | Severidade | Significado |
|---|---|---|
| `PTG-0501` | Erro | O operador não combina com os valores |
| `PTG-0502` | Erro | Divisão por zero |
| `PTG-0503` | Erro | Resultado grande demais |
| `PTG-0504` | Erro | Posição que não existe na lista |
| `PTG-0505` | Erro | O valor não é um número |
| `PTG-0506` | Erro | O valor não é verdadeiro nem falso |
| `PTG-0507` | Erro | O valor não é uma lista |
| `PTG-0508` | Erro | O número precisa ser inteiro |
| `PTG-0509` | Erro | `leia` ficou sem resposta |
| `PTG-0510` | Erro | `leia` usado em API, webhook ou MCP |
| `PTG-0511` | Erro | `botão` usado fora de uma página |
| `PTG-0512` | Erro | Função chamou a si mesma vezes demais |
| `PTG-0513` | Erro | Nada foi guardado com esse nome |
| `PTG-0514` | Erro | Esta versão do Node.js não tem SQLite |
| `PTG-0515` | Erro | O nome ainda não recebeu um valor |
| `PTG-0516` | Erro | `abra` não encontrou ou não conseguiu ler o arquivo |
| `PTG-0517` | Erro | A função não funciona em páginas |
| `PTG-0518` | Erro | A tabela não serve para aprender, agrupar ou procurar |
| `PTG-0519` | Erro | Não é um modelo, ou a linha não combina com ele |
| `PTG-0520` | Erro | A IA não respondeu ou recusou o pedido |
| `PTG-0521` | Erro | Falta algo na escolha da IA: serviço, chave, modelo ou programa |
| `PTG-0522` | Erro | Nada foi enviado, para proteger os dados |
| `PTG-0523` | Erro | O dado ou a coluna não serve para a conta |
| `PTG-0524` | Erro | Python ou R: falta o programa, a biblioteca ou o arquivo, ou o código falhou |
| `PTG-0599` | Erro | Erro inesperado |

Códigos aposentados, que não serão reutilizados: `PTG-0104`, `PTG-0201`, `PTG-0208`, `PTG-0209`, `PTG-0210`.

## Ambiente e CLI (`PTG-09xx`)

| Código | Severidade | Significado |
|---|---|---|
| `PTG-0901` | Erro | Node.js não encontrado para executar o código gerado |
| `PTG-0902` | Erro | Erro ao ler ou gravar arquivo ou pasta |
| `PTG-0903` | Erro | Arquivo `portugues.toml` inválido |
| `PTG-0904` | Erro | Comando ou opção desconhecida |
| `PTG-0905` | Erro | A porta do painel está em uso |
