# Palavras e símbolos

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
| `Ate` | `até`, `ate` | `to` | `hasta` |
| `Break` | `pare` | `break` | `rompe` |
| `Continue` | `continue` | `continue` | `continúa`, `continua` |
| `True` | `verdadeiro` | `true` | `verdadero` |
| `False` | `falso` | `false` | `falso` |
| `And` | `e` | `and` | `y` |
| `Or` | `ou` | `or` | `o` |
| `Not` | `não`, `nao` | `not` | `no` |
| `Repita` | `repita` | `repeat` | `repite` |
| `Vezes` | `vezes` | `times` | `veces` |

`Repita` e `Vezes` só valem em `repita 3 vezes`. Em outros lugares, são nomes comuns.

## 4. Funções prontas

A lista nos três idiomas está em [tipos.md](./tipos.md). Também são aceitas com e sem acento. Um nome seu não pode repetir o nome de uma função pronta (`PTG-0303`).

As funções de tabela são mais novas: `trate`, `complete`, `filtre`, `escolha`, `inclua`, `ordene`, `junte`, `resuma`, `calcule`, `compare`, `mostre`, `exporte` e `rode`. Se você criar uma função com um desses nomes, vale a sua. Assim os programas antigos continuam funcionando.

## 5. Valores

- **Número:** `42` ou `3.14`. Acima de 2^53 gera `PTG-0005`.
- **Texto:** entre aspas duplas.
  - Escapes: `\n`, `\t`, `\r`, `\"`, `\\`, `\{`.
  - `{expressão}` mostra um valor ou uma conta dentro do texto.

## 6. Linhas, recuo e símbolos

- Cada linha é uma instrução. Dentro de `(` e `[`, ou depois de um operador, ela pode continuar na linha seguinte.
- O recuo cria os blocos. Use 4 espaços. Um recuo diferente dos anteriores gera `PTG-0110`.
- Comentários: `// linha` e `/* bloco */`.
- Símbolos aceitos: `+ - * / % = == != < <= > >= ( ) [ ]`.
- `{`, `}`, `,`, `;`, `:` e `->` não são usados fora de textos. O compilador explica o que fazer (`PTG-0010`).

## 7. Referências

Veja [fontes.md](./fontes.md) (Unicode UAX #31, UTS #39, ECMA-262).
