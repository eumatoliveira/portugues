# Especificação v0.0.1 — Semântica de execução

## 1. Fonte única da verdade

O arquivo `.ptg` é a única fonte da verdade. O JavaScript emitido em `gerado/<destino>/` é artefato **derivado**, nunca editado à mão, contendo:

1. Cabeçalho avisando que é gerado e qual `.ptg` editar.
2. Comentário de origem imediatamente antes de cada instrução: `// arquivo.ptg:LINHA │ código original`.
3. Mapa de origem **ECMA-426** (`.mjs.map`) vinculado por `//# sourceMappingURL=`.

## 2. Escopos e imutabilidade

- Escopo léxico em bloco (`{ ... }`).
- `constante` não pode ser reatribuída (`PTG-0302`).
- `variável` pode ser reatribuída para valor compatível com o seu tipo.
- Não é permitido redeclarar o mesmo nome no mesmo escopo (`PTG-0303`).
- Sombreamento (*shadowing*) em escopos internos é permitido.
- Funções podem ser declaradas no topo em qualquer ordem (suporta recursão mútua e chamadas antes da definição).

## 3. Ponto de entrada

- Se existir função `principal()` (PT/ES) ou `main()` (EN), ela é chamada automaticamente ao final do módulo gerado.
- Instruções de nível superior são executadas em ordem antes de `principal()`.

## 4. Laços

- `para x em a..b`: `x` vai de `a` até `b - 1` (exclusivo). Se `a >= b`, não executa.
- `para x em a..=b`: `x` vai de `a` até `b` (inclusivo). Se `a > b`, não executa.
- `para x em lista`: percorre cada elemento na ordem de índice `0 .. tamanho(lista) - 1`.
- `pare` sai do laço mais interno; `continue` pula para a próxima iteração.
- `x` tem escopo restrito ao corpo do laço e é imutável no corpo.

## 5. Listas e índices

- Índices são base **0**.
- Acesso fora dos limites gera erro claro em tempo de execução no idioma do arquivo (em vez de retornar `undefined` silenciosamente como JS faz).
- `adicione(lista, item)` altera a lista adicionando `item` ao final.

## 6. Formatação de saída

- Booleanos: `verdadeiro`/`falso` (PT), `true`/`false` (EN), `verdadero`/`falso` (ES).
- Números: formatação decimal padrão IEEE-754.
- Listas: `[item1, item2, ...]`.
- Destino `backend`: `escreva` usa `console.log`.
- Destino `web`: `escreva` acrescenta uma linha em um contêiner legível na página `index.html`.

## 7. Determinismo e segurança na compilação

- Compilar o mesmo `.ptg` duas vezes produz bytes idênticos.
- A fase de compilação **nunca** executa código do usuário. Apenas `ptg executar` invoca o Node.js explicitamente.
- Identificadores que coincidem com palavras reservadas do ECMAScript (ex.: `class`, `new`, `default`) recebem sufixo seguro (`class$`) no JS emitido, sem alterar o nome que você vê no `.ptg`.
