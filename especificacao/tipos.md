# Especificação v0.0.1 — Sistema de tipos

Tipagem **estática, forte e inferida**. Todos os tipos são verificados antes da geração de JavaScript.

## 1. Tipos primitivos e compostos do MVP

| Canônico | PT | EN | ES | Representação JS no MVP |
|---|---|---|---|---|
| `Inteiro` | `Inteiro` | `Integer` | `Entero` | `number` (literais verificados até ±(2⁵³−1); `BigInt`/64 bits na v0.4) |
| `Real` | `Real` | `Real` | `Real` | `number` |
| `Texto` | `Texto` | `Text` | `Texto` | `string` |
| `Logico` | `Lógico` | `Boolean` | `Lógico` | `boolean` |
| `Lista<T>` | `Lista<T>` | `List<T>` | `Lista<T>` | `Array` |
| `Vazio` | `Vazio` | `Void` | `Vacío` | `undefined` (ausência de valor) |
| *(interno)* `Intervalo` | — | — | — | usado apenas em `para x em a..b` / `a..=b` |

## 2. Regras de inferência e compatibilidade

- `variável x = 10` → infere `Inteiro`.
- `variável x: Real = 10` → `Inteiro` é promovido automaticamente para `Real`.
- Promoção automática permitida **apenas** de `Inteiro` → `Real` (nunca o inverso, nunca `Texto` ↔ `Inteiro`).
- Aritmética `+ - * %`:
  - `Inteiro op Inteiro` → `Inteiro`.
  - Se um lado for `Real` → `Real`.
  - `+` também concatena `Texto + Texto` → `Texto` (não soma `Texto + Inteiro`).
- **Divisão `/`:** sempre retorna `Real` (`7 / 2 == 3.5`, igual a Python 3).
- Comparações `< <= > >=`: exigem dois números (`Inteiro` ou `Real`); retornam `Lógico`.
- Igualdade `== !=`: exige tipos compatíveis (mesmo tipo ou `Inteiro`/`Real`); retorna `Lógico`.
- Lógicos `e ou` e `não`: exigem `Lógico`; retornam `Lógico`.
- Unário `-`: exige `Inteiro` ou `Real`; mantém o tipo.
- Interpolação `"Olá, {nome}!"`: aceita qualquer valor que não seja `Vazio`, convertido em `Texto` pelo runtime (`escreva` formata booleanos no idioma do arquivo).
- Lista literal `[a, b]`: todos os elementos devem ser compatíveis (ex.: `[1, 2.5]` → `Lista<Real>`). Lista vazia `[]` exige anotação de tipo (`PTG-0208`).
- Índice `lista[i]`: `lista` deve ser `Lista<T>` e `i` deve ser `Inteiro`; resultado tem tipo `T`. Base **0**.
- Intervalo `a..b` e `a..=b`: `a` e `b` devem ser `Inteiro`; o laço `para` itera valores `Inteiro`.

## 3. Funções nativas

| Função (PT / EN / ES) | Assinatura |
|---|---|
| `escreva` / `print` / `escribe` | `(valor: qualquer não-Vazio) -> Vazio` |
| `tamanho` / `length` / `longitud` | `(x: Texto \| Lista<T>) -> Inteiro` |
| `adicione` / `add` / `agrega` | `(lista: Lista<T>, item: T) -> Vazio` |

## 4. Funções de usuário

- Parâmetros sempre exigem anotação de tipo.
- Tipo de retorno omitido equivale a `Vazio`.
- Funções com retorno diferente de `Vazio` exigem que **todos os caminhos** retornem um valor compatível (`PTG-0205`).
- `principal()` (ou `main()` em EN) não pode receber parâmetros nem declarar retorno diferente de `Vazio` (`PTG-0304`).
