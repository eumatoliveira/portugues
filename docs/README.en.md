<p align="center">
  <img src="imagens/logo.png" width="220" alt="Português language logo: two people in profile, a jaguar, a toucan and a macaw in a green and yellow forest">
</p>

# Português

[Official Documentation (Vercel)](https://portugues-docs.vercel.app) • [Leia em português](../README.md)

Português is a **research project** about making programming easier for neurodivergent people, for people with memory difficulties, and for anyone who wants to become a programmer or work with programming. It is still a test: the benefits are what the research wants to find out, and they have not been measured yet.

The same language can be written in Portuguese, English or Spanish:

```text
language english

name = read "What is your name?"
print "Hello, {name}!"

repeat 3 times
    print "Hooray!"
```

There are no braces, commas, colons or semicolons. Indentation shows what is inside each block.

It also learns from tables (`train`, `predict`, `accuracy`, `group`), opens CSV files and public datasets (`open`), finds similar texts (`find`) and talks to a language model (`ask`). The model runs on your computer with Ollama and nothing leaves it, unless you choose OpenRouter, OpenCode, an API key or a subscription. It does not do neural networks, images or language model training.

The compiler keeps an English copy of every program, with all symbols written, in `output/<project>/interno`.

## Start

It runs on Mac, Linux and Windows. You need [Node.js](https://nodejs.org) 22.13 or newer.

If there is a ready package on the [releases page](https://github.com/eumatoliveira/portugues/releases), download `portugues-lang.tgz` and run `npm install -g ./portugues-lang.tgz`. Otherwise, install from this folder. On a Mac, first build with [Rust](https://rustup.rs): `cargo build --release -p terminal`. On Windows, without building, `ptg` uses WSL with Ubuntu.

```powershell
npm install -g ./pacotes/npm
```

```powershell
ptg new my-project --language en
```

```powershell
ptg panel
```

In the panel (in Portuguese), choose the folder and press **Compilar** to build and start, or **Desligar** to stop. Each project becomes a normal repository in `output/<project>`, with pages, API, webhooks, MCP tools, a Dockerfile and its own step-by-step guide. The panel also has live charts, searchable logs, and a database area with a table editor, a relationship map, SQL and backups. It can also edit code, restore older versions, test and schedule functions, check project health, and manage redirects, maintenance mode and environment variables. Schedules, alerts and daily backups run only while the panel is open.

Commands in English: `new`, `run`, `build`, `watch`, `check`, `translate --to`, `panel`.

## Author

Created by **[Matheus Roberto (Mansilla - Oliveira) de Oliveira Souza](https://www.linkedin.com/in/matheus-ai-pm/)**, founder of **[mansi.lla](https://mansilla-it.vercel.app/)**.

## License

`MIT OR Apache-2.0`.
