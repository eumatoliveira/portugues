# Especificação v0.0.1 — Catálogo de diagnósticos (`PTG-XXXX`)

Todo diagnóstico possui código estável, severidade compatível com LSP (`Erro = 1`, `Aviso = 2`, `Info = 3`, `Dica = 4`), faixa (linha/coluna 1-based), mensagem curta em linguagem simples e sugestão de correção quando aplicável.

> Regra do projeto: **adicione o código neste catálogo antes de usá-lo no compilador.**

## Léxico (`PTG-00xx`)

| Código | Severidade | Significado |
|---|---|---|
| `PTG-0001` | Erro | Caractere inválido ou inesperado no código |
| `PTG-0002` | Erro | Texto (`"..."`) sem aspas de fechamento |
| `PTG-0003` | Erro | Sequência de escape inválida dentro de texto |
| `PTG-0004` | Erro | Comentário de bloco `/*` sem `*/` |
| `PTG-0005` | Erro | Número inválido ou `Inteiro` fora do limite seguro de 53 bits |
| `PTG-0006` | Erro | Interpolação `{...}` inválida ou sem `}` |
| `PTG-0007` | Aviso | Identificador visualmente confundível com outro (UTS #39 `skeleton`) |
| `PTG-0008` | Aviso | Identificador mistura alfabetos diferentes (UTS #39) |
| `PTG-0009` | Erro | Diretiva de idioma desconhecida ou fora da primeira linha |

## Sintaxe (`PTG-01xx`)

| Código | Severidade | Significado |
|---|---|---|
| `PTG-0101` | Erro | Palavra ou símbolo inesperado neste ponto |
| `PTG-0102` | Erro | Falta símbolo de fechamento (`}`, `)` ou `]`) |
| `PTG-0103` | Erro | Falta um nome (identificador) |
| `PTG-0104` | Erro | Falta um tipo válido |
| `PTG-0105` | Erro | Falta uma expressão |
| `PTG-0106` | Erro | `pare` ou `continue` usado fora de um laço |
| `PTG-0107` | Erro | `retorne` usado fora de uma função |
| `PTG-0108` | Erro | Alvo de atribuição inválido (só variável ou item de lista) |

## Tipos (`PTG-02xx`)

| Código | Severidade | Significado |
|---|---|---|
| `PTG-0201` | Erro | Tipos incompatíveis |
| `PTG-0202` | Erro | Condição de `se`/`enquanto` precisa ser `Lógico` |
| `PTG-0203` | Erro | Operador não funciona com os tipos informados |
| `PTG-0204` | Erro | Quantidade incorreta de argumentos na chamada |
| `PTG-0205` | Erro | Retorno incompatível ou função sem `retorne` em algum caminho |
| `PTG-0206` | Erro | `para` precisa de um intervalo (`1..5`) ou de uma `Lista` |
| `PTG-0207` | Erro | Só é possível usar `[indice]` em `Lista` com índice `Inteiro` |
| `PTG-0208` | Erro | Lista vazia precisa de tipo explícito (ex.: `constante a: Lista<Inteiro> = []`) |
| `PTG-0209` | Erro | Lista com tipos misturados |
| `PTG-0210` | Erro | Intervalo `a..b` precisa de dois valores `Inteiro` |
| `PTG-0211` | Erro | Tentou chamar algo que não é uma função |

## Escopo (`PTG-03xx`)

| Código | Severidade | Significado |
|---|---|---|
| `PTG-0301` | Erro | Nome usado antes de ser declarado |
| `PTG-0302` | Erro | Tentou mudar o valor de uma `constante` |
| `PTG-0303` | Erro | Nome já declarado neste mesmo escopo |
| `PTG-0304` | Erro | `principal` / `main` não pode ter parâmetros nem retorno |

## Tradução (`PTG-04xx`)

| Código | Severidade | Significado |
|---|---|---|
| `PTG-0401` | Erro | Um nome escolhido por você vira palavra reservada no idioma de destino |
| `PTG-0402` | Erro | Não foi possível traduzir porque há erros léxicos no arquivo |

## Ambiente e CLI (`PTG-09xx`)

| Código | Severidade | Significado |
|---|---|---|
| `PTG-0901` | Erro | Node.js não encontrado para executar o código gerado |
| `PTG-0902` | Erro | Erro ao ler ou gravar arquivo ou pasta |
| `PTG-0903` | Erro | Arquivo `portugues.toml` inválido |
| `PTG-0904` | Erro | Destino de compilação inválido (use `backend` ou `web`) |
