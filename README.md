<p align="center">
  <img src="docs/imagens/logo.png" width="260" alt="Logo da linguagem Português: duas pessoas de perfil, uma onça, um tucano e uma arara em uma floresta verde e amarela">
</p>

<h1 align="center">Português</h1>

<p align="center">
  <img src="docs/imagens/bandeira-brasil.png" width="48" alt="Bandeira do Brasil"><br>
  Uma linguagem de programação simples, em português.<br>
  <a href="https://portugues-docs.vercel.app"><strong>Documentação oficial (Vercel)</strong></a> • <a href="docs/README.en.md">Read in English</a>
</p>

## Vídeo

<p align="center">
  <a href="https://portugues-docs.vercel.app/assets/ads-portugues.mp4"><img src="docs/imagens/video-capa.jpg" width="720" alt="Assistir ao vídeo de apresentação da linguagem Português, 13 segundos, em português e com legendas"></a>
</p>

E se programar fosse tão simples quanto escrever uma frase em português? Em 13 segundos, conheça uma linguagem sem chaves, sem ponto e vírgula e sem palavras em inglês. Clique na imagem para assistir.

*What if coding were as simple as writing a sentence in Portuguese? In 13 seconds, meet a language with no braces, no semicolons and no English words. Click the image to watch (in Portuguese).*

*¿Y si programar fuera tan simple como escribir una frase en portugués? En 13 segundos, conoce un lenguaje sin llaves, sin punto y coma y sin palabras en inglés. Haz clic en la imagen para ver el video (en portugués).*

## O que é

O Português é um projeto de **pesquisa**. Ele estuda como facilitar a programação para:

- pessoas neurodivergentes;
- pessoas com esquecimento;
- quem quer se tornar programador ou trabalhar com programação.

A linguagem ainda está em teste. Os benefícios para esses públicos são o que a pesquisa quer descobrir, e ainda não foram medidos.

## Como é o código

```text
idioma português

nome = leia "Qual é o seu nome?"
escreva "Olá, {nome}!"

repita 3 vezes
    escreva "Viva!"
```

Não há chaves, vírgulas, dois-pontos nem ponto e vírgula. Os parênteses só aparecem no meio de contas e condições. O espaço no começo da linha mostra o que está dentro de cada bloco.

O que foi pensado para ajudar:

- **Palavras em vez de símbolos:** `e`, `ou`, `não`, `até`.
- **Acento é opcional** nas palavras da linguagem: `função` e `funcao` funcionam.
- **Erros curtos**, com o lugar exato e uma sugestão.
- **Cores com um só significado.** O amarelo mostra onde cada nome foi criado. Veja a [legenda](pacotes/vscode/README.md).
- **Três idiomas:** português, inglês e espanhol, com tradução automática entre eles.

## Inteligência artificial

O programa aprende com uma tabela, sem instalar nada a mais:

```text
casas = abra "casas.csv"
modelo = treine casas
escreva preveja modelo [75 2 "Praia"]
```

Também dá para agrupar dados, procurar textos parecidos e conversar com um modelo de linguagem. A IA roda no seu computador, com o Ollama, e nada sai dele. Se você escolher, também dá para usar OpenRouter, OpenCode, uma chave de API ou uma assinatura. Veja o [guia](docs/guia.md#10-aprender-com-dados) e os [exemplos](docs/exemplos/ia).

Não faz redes neurais, imagens nem treino de modelos de linguagem.

## Como começar

Funciona em Mac, Linux e Windows. Você precisa do [Node.js](https://nodejs.org) 22.13 ou mais novo.

1. Instale. Se houver um pacote pronto na [página de versões](https://github.com/eumatoliveira/portugues/releases), baixe `portugues-lang.tgz` e rode, na pasta do arquivo:

   ```powershell
   npm install -g ./portugues-lang.tgz
   ```

   Sem pacote pronto, abra um terminal nesta pasta. No Mac, compile antes com o [Rust](https://rustup.rs): `cargo build --release -p terminal`. No Linux x64 não precisa. No Windows, sem compilar, o `ptg` usa o WSL com Ubuntu.

   ```powershell
   npm install -g ./pacotes/npm
   ```

2. Crie um projeto:

   ```powershell
   ptg novo meu-projeto
   ```

3. Abra o painel:

   ```powershell
   ptg painel
   ```

4. No painel, escolha a pasta e clique em **Compilar**. O projeto liga sozinho.
5. Para parar, clique em **Desligar** ou em **Desligar tudo**.

## Painel

O painel é uma página que roda só no seu computador. Nele você pode:

- ver os projetos, o tamanho, os erros e se estão ligados;
- ver gráficos de pedidos, processador, memória e disco;
- compilar, desligar e desinstalar;
- ligar o Docker e usar o projeto dentro dele;
- criar e mudar tabelas, colunas e linhas do banco de dados, ver o mapa das ligações, usar SQL e baixar CSV;
- fazer cópias do banco, na hora ou uma por dia, e voltar para uma delas;
- procurar nos registros e baixar em CSV;
- escrever e salvar os arquivos `.ptg`, e voltar para uma versão antiga;
- testar funções e chamar uma função na hora marcada;
- conferir a saúde do projeto: alertas, erros agrupados e religar se ele parar;
- ver conselhos do que arrumar e o histórico do que foi feito;
- criar redirecionamentos, página de erro e aviso de manutenção;
- guardar variáveis e senhas fora do código;
- mudar cor, fonte, tema e porta;
- instalar o que falta. O PowerShell abre como administrador e pergunta antes de cada programa.

A agenda, os alertas e a cópia diária só funcionam com o painel aberto.

## VS Code

A extensão fica em [pacotes/vscode](pacotes/vscode/README.md). Ela colore o código, mostra os erros e gera o projeto quando você salva. Os botões **Compilar** e **Desligar** ficam na barra de baixo.

## O que é gerado

Cada projeto vira um repositório comum em `output/<projeto>`, com um passo a passo próprio:

| Você escreve | Vira |
|---|---|
| `ola.ptg` | Programa de terminal |
| `loja.web.ptg` | Página, com botões e campos |
| `contas.api.ptg` | API |
| `pedidos.webhook.ptg` | Webhook com assinatura conferida |
| `estoque.mcp.ptg` | Ferramenta para assistentes de IA (MCP) |

Você escreve em português. O compilador guarda o mesmo programa em inglês, na pasta `interno`, e gera JavaScript para rodar. O `Dockerfile` e o `package.json` são seus: pode mudar e colocar pacotes do npm.

## Comandos

| Comando | O que faz |
|---|---|
| `ptg novo meu-projeto` | Cria um projeto |
| `ptg executar ola.ptg` | Roda um programa |
| `ptg compilar` | Atualiza a pasta `output` |
| `ptg observar` | Compila a cada mudança |
| `ptg verificar` | Mostra os erros |
| `ptg traduzir ola.ptg --para en` | Traduz o código |
| `ptg painel` | Abre o painel |

## Pastas

| Pasta | O que tem |
|---|---|
| `crates/compilador` | O compilador, em Rust |
| `crates/terminal` | O comando `ptg` e os testes |
| `pacotes/npm` | Instalador do `ptg` e o painel |
| `pacotes/vscode` | Extensão do VS Code |
| `docs` | [Guia](docs/guia.md), [exemplos](docs/exemplos), [especificação](docs/especificacao), [plano](docs/ROADMAP.md) e [catálogo de ferramentas](docs/catalogo-ecossistema.md) |

Para mudar o compilador, use `cargo test --workspace`.

## Quem criou

A linguagem foi criada por **[Matheus Roberto (Mansilla - Oliveira) de Oliveira Souza](https://www.linkedin.com/in/matheus-ai-pm/)**, fundador da **[mansi.lla](https://mansilla-it.vercel.app/)**.

LinkedIn: [www.linkedin.com/in/matheus-ai-pm](https://www.linkedin.com/in/matheus-ai-pm)

## Licença

`MIT OR Apache-2.0`. Veja [LICENSE-MIT](LICENSE-MIT) e [LICENSE-APACHE](LICENSE-APACHE).
