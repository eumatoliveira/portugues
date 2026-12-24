# Princípios de acessibilidade cognitiva

A linguagem Português busca reduzir a carga cognitiva de pessoas com TDAH, autismo, dislexia, deficiência intelectual ou esquecimento. São princípios de projeto: o efeito ainda precisa ser medido com essas pessoas.

## Regras para a sintaxe

1. **Uma ideia por linha:** instruções encerram na quebra de linha.
2. **Previsibilidade:** a mesma frase sempre produz o mesmo resultado (sem "mágica" implícita).
3. **Sem símbolos obscuros:** palavras legíveis (`e`, `ou`, `não`, `para`, `em`) no lugar de `&&`, `||`, `!`.
4. **Acentos flexíveis nas palavras-chave:** `função` e `funcao` funcionam igual — evita travar por digitação.
5. **Recuo no lugar de chaves:** o que se vê na tela é o que o programa faz. Menos símbolos para lembrar.
6. **Idioma nativo:** programar em Português, English ou Español remove a barreira de inglês técnico para quem está começando.

## Regras para os diagnósticos

1. **Máximo de 3 frases** na explicação principal.
2. **Sem jargão sem tradução:** diga "Não dá para usar `-` entre texto e número", não "type mismatch".
3. **Sempre mostrar o trecho exato** com `^` apontando o problema e linha/coluna 1-based.
4. **Sugestão prática de correção:** mostrar um exemplo de como corrigir.
5. **Tom neutro e respeitoso:** nunca culpar a pessoa.

## Regras para a página `web` gerada

- Contraste alto, tipografia legível, espaçamento amplo e respeito a `prefers-color-scheme`.
- Saída de `escreva` aparece em uma área clara com `role="log"` e `aria-live="polite"`.
