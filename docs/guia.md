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
- Sem escrever código: abra **Dados e treino** no painel. Ele busca dados, limpa, treina e guarda o programa pronto.
- O limite é de 20 mil linhas e 200 colunas.

Um modelo pode errar e repetir preconceitos dos dados. Não use sozinho para decidir sobre pessoas, saúde ou dinheiro.

### Limpar e organizar

```text
bruto = abra "vendas.csv"
dados = trate bruto
dados = complete dados "valor"
dados = filtre dados "valor >= 100"
dados = ordene dados "valor" "decrescente"
mostre dados
```

Cada função devolve uma tabela nova. A antiga e o arquivo não mudam.

| Função | O que faz |
|---|---|
| `trate` | Tira espaços, linhas vazias e repetidas. `n/a` vira vazio. `R$ 1.234,50` vira número |
| `complete` | Preenche os vazios: o valor do meio nos números, o mais comum nos textos. Ou o valor que você disser |
| `filtre` | Fica só com as linhas da condição. Use `=`, `!=`, `>`, `>=`, `<` ou `<=` |
| `escolha` | Fica só com algumas colunas: `escolha dados ["cidade" "valor"]` |
| `inclua` | Põe uma coluna: `inclua dados "ano" 2026` |
| `ordene` | Do menor para o maior, ou `"decrescente"` |
| `junte` | Une duas tabelas pela coluna com o mesmo nome: `junte vendas cidades "cidade"` |
| `mostre` | Desenha a tabela no terminal |
| `exporte` | Salva em CSV: `exporte "limpas.csv" dados`. Fica na pasta `dados` do projeto gerado |

Diga a coluna pelo nome. Pela posição, a primeira é 0.

### Estatística

```text
bruto = abra "vendas.csv"
dados = trate bruto
mostre resuma dados
mostre resuma dados "cidade"
escreva calcule "média" dados "valor"
mostre compare dados "cidade" "valor"
```

- `resuma` descreve cada coluna. Com o nome de uma coluna, junta as linhas por ela e tira as médias.
- `calcule` faz `soma`, `média`, `mediana`, `desvio`, `mínimo`, `máximo`, `quantidade`, `mais comum` e `correlação`. A correlação precisa de duas colunas.
- `compare` diz se a média de dois grupos é diferente (teste t de Welch). Um **valor p** pequeno, como menos de 0.05, mostra que a diferença dificilmente é só sorte. Ele não diz se ela é grande ou importante.

### Usar Python ou R

Para o que a linguagem não faz, coloque um arquivo `.py` ou `.R` na pasta do projeto, com uma função chamada `principal`:

```python
def principal(dados):
    return dados.describe()
```

```text
dados = abra "vendas.csv"
escreva rode "analise.py" dados
```

- No Python, a tabela chega como um `DataFrame` do pandas. Sem o pandas, chega como uma lista de dicionários. No R, chega como um `data.frame`.
- Instale o [Python](https://www.python.org/downloads/) ou o [R](https://cran.r-project.org/) antes. Se faltar uma biblioteca, a mensagem mostra o comando. Nada é instalado sozinho.
- Uma pasta `.venv` no projeto é usada primeiro.
- O arquivo roda com as suas permissões, sem as senhas do projeto, por até 10 minutos. Use só código em que você confia.
- `rode`, `exporte` e `abra` não funcionam em páginas.

## 11. Conversar com uma IA

```text
escreva pergunte "Explique o que é uma variável"

regras = ["A loja abre às 9 horas." "Trocas em até 7 dias."]
escreva pergunte "Que horas abre?" regras
escreva encontre "trocar um produto" regras
```

- `pergunte` fala com um modelo de linguagem. Com uma lista de textos, ele responde com base nela.
- `encontre` mostra até 3 textos parecidos com a pergunta. Não precisa de IA ligada.

Sem ajuste nenhum, `pergunte` usa o [Ollama](https://ollama.com) no seu computador. Instale e baixe um modelo antes. **Nada sai do computador:** endereços de fora e modelos na nuvem são bloqueados, com um aviso.

Para usar outra IA, abra **IA** no painel. A tela diz o que sai do computador antes de salvar.

| `IA_SERVICO` | O que usa | O que você precisa |
|---|---|---|
| vazio | Ollama, ou outro programa neste computador | Um modelo baixado |
| `assinatura-codex` | Sua conta do ChatGPT, pelo Codex | Instalar o Codex e usar `codex login` |
| `assinatura-opencode` | A conta ligada ao OpenCode | Instalar o OpenCode e usar `opencode auth login` |
| `openrouter` | OpenRouter | Chave e modelo |
| `opencode` | OpenCode Zen | Chave e modelo |
| `openai`, `claude`, `gemini` | O serviço com esse nome | Chave e modelo |
| `outro` | Outro serviço no formato da OpenAI | Endereço com `https` e modelo |

As outras variáveis são `IA_MODELO`, `IA_CHAVE`, `IA_ENDERECO` (terminado em `/v1`) e `IA_MODELO_BUSCA`, o modelo que transforma textos em números para `encontre`.

**Como seus dados são protegidos**

- A chave fica no arquivo `.env` do projeto. Ela não vai para o Git, não volta para a tela e é apagada quando você troca de serviço. O arquivo não é criptografado.
- No OpenRouter, o pedido só aceita empresas que declaram não guardar os dados nem usar em treino.
- Os programas de assinatura rodam em uma pasta vazia, sem terminal e sem as senhas do projeto. O OpenCode fica sem nenhuma ferramenta. O Codex ainda consegue abrir imagens e envia as suas instruções dele (`AGENTS.md`).
- A assinatura é para o seu próprio uso. Em um site ou API para outras pessoas, use uma chave.
- A assinatura Claude Pro ou Max não entra na lista: a Anthropic não permite que outros programas usem essa conta. Use uma chave.

Com um serviço de fora, pode haver custo. `abra` e `pergunte` ainda não funcionam em páginas.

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
