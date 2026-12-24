# Especificação v0.0.1 — Léxico multilíngue

Codificação obrigatória: **UTF-8**. Terminadores de linha `\n` e `\r\n` são aceitos; posições (linha e coluna) são **1-based em caracteres Unicode**.

## 1. Diretiva de idioma (por arquivo)

A primeira linha significativa (ignorando linhas em branco e comentários) pode declarar o idioma de superfície do arquivo:

| Idioma | Diretiva aceita (com ou sem acento) | Padrão de entrada |
|---|---|---|
| Português (`pt`) | `idioma português` / `idioma portugues` | `principal` |
| English (`en`) | `language english` | `main` |
| Español (`es`) | `idioma español` / `idioma espanol` | `principal` |

Sem diretiva, o padrão é **Português (`pt`)**. Diretiva desconhecida ou fora do topo gera `PTG-0009`.

> **Por que idioma por arquivo?** Aceitar PT + EN + ES simultaneamente reservaria palavras curtas como `y`, `o`, `e`, `en`, `si`, `no`, impedindo nomes úteis em outro idioma (ex.: coordenada `y` em Português).

## 2. Normalização e identificadores

- Identificadores seguem o perfil padrão do **Unicode UAX #31** (`XID_Start` ou `_` no início; `XID_Continue` na continuação), validado pelo crate `unicode-ident`.
- Identificadores são normalizados com **NFC** (`unicode-normalization`). Dois identificadores com a mesma forma NFC são iguais (`média` composto = `me´dia` decomposto).
- Acentos são **significativos** em identificadores de usuário (`média` ≠ `media`).
- Verificação de segurança (**Unicode UTS #39**): o compilador emite o aviso `PTG-0007` se dois identificadores no mesmo arquivo tiverem o mesmo `skeleton` (confusáveis visuais) e `PTG-0008` se um identificador misturar scripts suspeitos.

## 3. Palavras reservadas (PT / EN / ES)

Palavras-chave do idioma ativo são reconhecidas **com e sem acento** (ex.: `função` e `funcao` geram o mesmo token `Func`).

| Canônico | Português | English | Español |
|---|---|---|---|
| `Func` | `função`, `funcao` | `function` | `función`, `funcion` |
| `Var` | `variável`, `variavel` | `variable` | `variable` |
| `Const` | `constante` | `constant` | `constante` |
| `Return` | `retorne` | `return` | `retorna` |
| `If` | `se` | `if` | `si` |
| `Else` | `senão`, `senao` | `else` | `sino` |
| `While` | `enquanto` | `while` | `mientras` |
| `For` | `para` | `for` | `para` |
| `In` | `em` | `in` | `en` |
| `Break` | `pare` | `break` | `rompe` |
| `Continue` | `continue` | `continue` | `continúa`, `continua` |
| `True` | `verdadeiro` | `true` | `verdadero` |
| `False` | `falso` | `false` | `falso` |
| `And` | `e` | `and` | `y` |
| `Or` | `ou` | `or` | `o` |
| `Not` | `não`, `nao` | `not` | `no` |

## 4. Nomes de tipos e funções nativas

Reconhecidos em posição de tipo (tipos, com ou sem acento) e no escopo global (funções nativas):

| Canônico | Português | English | Español |
|---|---|---|---|
| Tipo inteiro | `Inteiro` | `Integer` | `Entero` |
| Tipo real | `Real` | `Real` | `Real` |
| Tipo texto | `Texto` | `Text` | `Texto` |
| Tipo lógico | `Lógico`, `Logico` | `Boolean` | `Lógico`, `Logico` |
| Tipo lista | `Lista` | `List` | `Lista` |
| Tipo vazio | `Vazio` | `Void` | `Vacío`, `Vacio` |
| Imprimir | `escreva` | `print` | `escribe` |
| Tamanho | `tamanho` | `length` | `longitud` |
| Adicionar item | `adicione` | `add` | `agrega` |

## 5. Literais

- **Inteiro:** dígitos decimais (`0`, `42`, `1000`). Deve caber no intervalo seguro IEEE-754 de 53 bits (`-(2^53 - 1)` .. `2^53 - 1`); fora disso → `PTG-0005`.
- **Real:** dígitos com ponto decimal (`3.14`, `0.5`). Atenção: `1..5` são dois inteiros separados pelo token `..`, não um real.
- **Texto:** entre aspas duplas `"..."`.
  - Escapes aceitos: `\n`, `\t`, `\r`, `\"`, `\\`, `\{`.
  - Interpolação simples: `{identificador}` (apenas um identificador simples no MVP; expressões ficam para v0.4).
  - Escape ou fechamento inválido → `PTG-0002`, `PTG-0003` ou `PTG-0006`.

## 6. Comentários e separadores

- Comentário de linha: `// ...` até `\n`.
- Comentário de bloco: `/* ... */` (não aninhado no MVP); sem fechamento → `PTG-0004`.
- Operadores e pontuação: `+` `-` `*` `/` `%` `=` `==` `!=` `<` `<=` `>` `>=` `->` `..` `..=` `(` `)` `{` `}` `[` `]` `,` `:` `;`.
- **Quebra de linha:** encerra a instrução quando não estamos dentro de `()` ou `[]` e o token anterior não exige continuação (operador binário, unário, `,`, `:`, `->`, `=`, `{`, `(`, `[`). `;` é opcional.

## 7. Referências

Veja [fontes.md](./fontes.md) (Unicode UAX #31, UTS #39, ECMA-262).
