# Guia da linguagem

Cada parte cabe em uma tela. Você pode ler fora de ordem.

## 1. Escrever e guardar nomes

```text
escreva "Olá!"
nome = "Ana"
pontos = 0
pontos = pontos + 1
escreva "{nome} tem {pontos} ponto"
```

- `nome = valor` cria o nome. Usar de novo muda o valor.
- Dentro do texto, `{ }` mostra um valor ou uma conta.
- `//` começa um comentário.

## 2. Perguntar

```text
nome = leia "Qual é o seu nome?"
idade = leia número "Quantos anos você tem?"
```

`leia` devolve texto. `leia número` devolve número.

## 3. Decidir

```text
se idade = 18
    escreva "Acabou de virar adulto"
senão se idade > 18
    escreva "Adulto"
senão
    escreva "Menor de idade"
```

Use 4 espaços no começo da linha para dizer o que está dentro. Compare com `=`, `!=`, `<`, `<=`, `>`, `>=`. Junte com `e`, `ou`, `não`.

## 4. Repetir

```text
repita 3 vezes
    escreva "Viva!"

para n em 1 até 5
    escreva n

para fruta em ["uva" "manga"]
    escreva fruta

enquanto pontos < 10
    pontos = pontos + 1
```

`1 até 5` inclui o 5. `pare` sai da repetição. `continue` pula para a próxima volta.

## 5. Listas

```text
notas = [7 8.5 10]
adicione notas 9
escreva notas[0]
escreva tamanho notas
```

Os itens são separados por espaço. A primeira posição é 0.

## 6. Funções

```text
função média a b
    retorne (a + b) / 2

escreva média 7 9

se média(7 9) > 5
    escreva "Passou"
```

**Quando usar parênteses?** Só no meio de uma conta ou depois de `se` e `enquanto`. No começo da linha e depois de `=`, `retorne` ou `em`, não precisa. A escrita antiga, com parênteses, continua funcionando.

Uma função sem valores roda só com o nome dela na linha. Para enviar um número negativo, deixe o sinal junto do número: `média 7 -2`.

## 7. Guardar para depois

```text
guarde "recorde" 50
escreva busque "recorde" 0
```

O segundo valor de `busque` é usado quando nada foi guardado. Em programas, APIs, webhooks e MCP, os dados ficam em um banco SQLite do projeto. Em páginas, ficam no navegador de quem usa.

No painel, abra **Tabelas** para ver e mudar esses valores. Você também pode criar outras tabelas ali, mas o código `.ptg` ainda só usa a tabela `dados`.

## 8. Páginas

Salve com o final `.web.ptg`:

```text
título "Contador"
total = 0

função somar
    total = total + 1
    limpe
    escreva total

botão "Somar" somar
```

As cores, a fonte, o tamanho e as animações ficam em `portugues.toml`, na parte `[aparencia]`, ou no painel.

## 9. API, webhook e MCP

Nestes arquivos, cada função vira um endereço ou uma ferramenta:

| Final do nome | Como chamar |
|---|---|
| `.api.ptg` | `POST /api/<arquivo>/<função>` com JSON |
| `.webhook.ptg` | `POST /webhooks/<arquivo>/<função>` com a assinatura `x-hub-signature-256` |
| `.mcp.ptg` | Um assistente de IA encontra e usa a função |

O comentário logo acima da função explica para que ela serve.

**Webhook:** guarde a senha em `WEBHOOK_SEGREDO`, na tela **Variáveis** do painel. O GitHub espera a resposta por 10 segundos. Se ele repetir a mesma entrega, a função não roda de novo. Essa lembrança some quando o projeto é desligado.

**MCP:** a ferramenta aceita texto, número, verdadeiro/falso e lista.

## 10. Aprender com dados

```text
notas = [[2 "reprovado"] [3 "reprovado"] [8 "aprovado"] [9 "aprovado"]]
modelo = treine notas
escreva preveja modelo [7]
```

Cada linha da tabela é um exemplo. **A última coluna é a resposta.** Se ela é um número, o modelo prevê números. Se é um texto, ele escolhe um dos textos.

Para usar um arquivo, coloque o `.csv` na pasta do projeto. A primeira linha dele é o nome das colunas.

```text
dados = abra "casas.csv"
modelo = treine dados
escreva acerto modelo
escreva agrupe dados 3
```

- `acerto` vai de 0 a 100. Ele usa linhas que o modelo não viu no treino, e precisa de 10 linhas ou mais. Com poucas linhas, a nota varia muito.
- Tire do arquivo as colunas que entregam a resposta, como o número de cadastro. Elas dão uma nota alta que não vale na vida real.
- `agrupe` junta linhas parecidas e devolve o número do grupo de cada uma.
- `abra` também aceita um endereço `https://` de um CSV, um `.txt` (cada parágrafo vira um texto) e conjuntos públicos do Hugging Face: `abra "huggingface:scikit-learn/iris"` (até 1000 linhas).
- `guarde "meu modelo" modelo` guarda o modelo para usar depois.
- O limite é de 20 mil linhas e 200 colunas.

Um modelo pode errar e repetir preconceitos dos dados. Não use sozinho para decidir sobre pessoas, saúde ou dinheiro.

## 11. Conversar com uma IA

```text
escreva pergunte "Explique o que é uma variável"

regras = ["A loja abre às 9 horas." "Trocas em até 7 dias."]
escreva pergunte "Que horas abre?" regras
escreva encontre "trocar um produto" regras
```

- `pergunte` fala com um modelo de linguagem. Com uma lista de textos, ele responde com base nela.
- `encontre` mostra até 3 textos parecidos com a pergunta. Não precisa de IA ligada.

Sem ajuste nenhum, `pergunte` procura o [Ollama](https://ollama.com) no seu computador. Instale e baixe um modelo antes. Para usar outro serviço no formato da OpenAI, preencha na tela **Variáveis** do painel:

| Nome | O que é |
|---|---|
| `IA_ENDERECO` | Endereço do serviço, terminado em `/v1` |
| `IA_MODELO` | Nome do modelo |
| `IA_CHAVE` | Senha do serviço, se ele pedir |
| `IA_MODELO_BUSCA` | Modelo que transforma textos em números, para `encontre` |

Com um serviço de fora, suas perguntas e textos saem do computador e podem ter custo. `abra` e `pergunte` ainda não funcionam em páginas.

## 12. Outros idiomas

A primeira linha escolhe o idioma: `idioma português`, `language english` ou `idioma español`. Sem essa linha, é português. Para traduzir:

```powershell
ptg traduzir ola.ptg --para en
```

Os nomes que você criou e os textos não são traduzidos.

## 13. A forma interna

Você só escreve em português. Ao compilar, o `ptg` também grava o mesmo programa em inglês, com todos os símbolos, em `output/<projeto>/interno`:

| Você escreve | Forma interna |
|---|---|
| `escreva busque "pontos" 0` | `print(load("pontos" 0))` |
| `idade = leia número "Idade?"` | `idade = number(read("Idade?"))` |

Não precisa abrir nem mudar essa pasta. Ela é refeita a cada compilação. Se um nome seu já é uma palavra da linguagem em inglês, a cópia daquele arquivo não é feita, e o programa funciona igual.
