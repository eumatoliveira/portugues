# Português — Linguagem de Programação (MVP v0.3)

Linguagem de programação multiparadigma com superfície de **linguagem natural controlada** em **Português**, **English** e **Español**, compilada por um núcleo escrito em **Rust** para **JavaScript ES Modules** (`.mjs`) com comentários de origem e mapa de origem ECMA-426.

> [Read in English → README.en.md](./README.en.md)

## Princípios

- **`.ptg` é a única fonte da verdade:** cada instrução no JS gerado leva `// arquivo.ptg:LINHA │ código original` + `.mjs.map` (ECMA-426).
- **Acessibilidade cognitiva:** chaves `{}` explícitas, uma ideia por linha, palavras-chave aceitas com ou sem acento, diagnósticos curtos `PTG-XXXX` com sugestão de correção (`especificacao/acessibilidade.md`).
- **Compilador 100% CPU e offline:** não exige GPU nem LLM. Assistente local opcional via RAG fica para a v0.6+.
- **Núcleo puro + Adapters:** `compilador/` não faz I/O nem executa processos; efeitos externos ficam isolados em `terminal/`.
- **Segurança básica desde o dia 1:** sem `eval`, escape seguro de palavras reservadas do ECMAScript e nenhuma instalação automática sem confirmação.

## Estrutura do repositório

| Pasta | Conteúdo |
|---|---|
| `compilador/` | Crate puro em Rust: léxico (NFC/XID/UTS #39), parser Pratt, AST canônica, tipos, diagnósticos, gerador JS, mapa ECMA-426 e tradutor PT/EN/ES |
| `terminal/` | Binário CLI `ptg` + adapters (`ExecutorNode`, `projeto.rs`, `observador.rs`, `observabilidade.rs`) e harness golden |
| `especificacao/` | Especificação formal v0.0.1 (`lexico.md`, `gramatica.ebnf`, `tipos.md`, `semantica.md`, `diagnosticos.md`, `acessibilidade.md`, `fontes.md`) |
| `conhecimento/` | Curadoria do ecossistema (MCPs, APIs, webhooks, open source Rust, Hugging Face, GitHub e Stack Overflow) |
| `exemplos/` | Programas oficiais em PT, EN, ES e projeto multi-destino (`api.backend.ptg` + `loja.web.ptg`) |
| `testes/casos/` | Casos golden de saída e erro |
| `documentacao/` | Roadmap completo (inclui GPU NVPTX, COBOL, mainframe, `ptg ambiente`, RAG/LLM local) |
| `pacote-npm/` | Pacote npm (`portugues-lang`) que instala o comando global `ptg` com binário release |
| `prototipo-v0.6/` | Legado de referência (gerador regex/templates, ML em Python, `colab/`, `cloud/`; `Portugol-Studio` excluído por licença LGPL/GPL) |

## Primeiro programa

```text
idioma português
função principal() {
    constante nome = "Matheus"
    escreva("Olá, {nome}!")
    para número em 1..=5 {
        escreva(número)
    }
    escreva("Bem-vindo à linguagem Português!")
}
```

## Comandos da CLI `ptg`

```powershell
# Compilar e executar (requer Node.js no PATH)
cargo run -p terminal --bin ptg -- executar exemplos/ola.ptg

# Gerar destinos backend e web
cargo run -p terminal --bin ptg -- compilar exemplos/projeto

# Observar mudanças e recompilar só o destino afetado
cargo run -p terminal --bin ptg -- observar exemplos/projeto

# Verificar erros (texto ou JSON estilo LSP)
cargo run -p terminal --bin ptg -- verificar exemplos/erro_tipo.ptg
cargo run -p terminal --bin ptg -- verificar exemplos/erro_tipo.ptg --formato json

# Traduzir preservando comentários e formatação
cargo run -p terminal --bin ptg -- traduzir exemplos/ola.ptg --para es
```

Aliases EN/ES: `new`/`nuevo`, `run`/`ejecutar`, `build`/`compila`, `check`/`verifica`, `watch`, `translate`/`traduce`.

## Licença

Dupla licença `MIT OR Apache-2.0` (`LICENSE-MIT` e `LICENSE-APACHE`).
