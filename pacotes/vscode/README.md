# Português (.ptg) para VS Code

Cores, erros e botões para arquivos `.ptg` em português, inglês e espanhol. Precisa do comando `ptg` instalado.

## Botões

| Botão | O que faz |
|---|---|
| Compilar | Gera o projeto e liga o servidor |
| Desligar | Para o servidor do projeto |
| Executar no terminal | Roda um programa `.ptg` comum |
| Abrir painel | Abre o painel no navegador |

**Salvar** um arquivo `.ptg` atualiza a pasta `output` e sublinha os erros.

## Legenda das cores

| O que é | Exemplo | Tema escuro | Tema claro |
|---|---|---|---|
| **Palavras da linguagem** (negrito) | `se`, `função`, `retorne` | `#FF9FD0` rosa | `#A3195B` |
| Funções suas | `dobro 4` | `#7CC4FF` azul | `#0B5394` |
| **Funções prontas** (negrito) | `escreva "Olá"` | `#5BE7E0` ciano | `#00615C` |
| Nome criado aqui | `total = 0`, `para item` | `#FFD166` amarelo | `#7A4B00` |
| Textos | `"Olá"` | `#FFB38A` laranja | `#9A3412` |
| Números e lógicos | `10`, `verdadeiro` | `#C4B5FD` lilás | `#5B21B6` |
| Nome usado de novo | `total` | `#EAF0F6` quase branco | `#1F2937` |
| Sinais | `+`, `=`, `( )` | `#C3CCD8` cinza | `#475569` |
| Comentários | `// nota` | `#A3AEBF` cinza | `#5A6472` |

## Regras

1. Cada cor tem um só significado, igual nos três idiomas.
2. O contraste é de pelo menos 7:1 no escuro (medido sobre `#1C1F2B`) e 5,9:1 no claro (sobre branco).
3. Palavras da linguagem ficam em negrito, para não depender só da cor.
4. Não usamos itálico.
5. As cores valem só para `.ptg`. O seu tema não muda nos outros arquivos.
6. A linha `idioma ...` no topo escolhe quais palavras são coloridas.

O tema claro é reconhecido pelo nome (`Light`, `Claro`, `Day`, `Dawn`, `Latte`).
Para trocar uma cor, edite `gerar-extensao.cjs` e rode `node pacotes/vscode/gerar-extensao.cjs`.
