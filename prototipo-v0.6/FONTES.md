# Biblioteca de referência

Materiais de terceiros permanecem sob as licenças de origem. Os arquivos de referência não são importados como dependências do motor. Confira as licenças antes de redistribuir. Os arquivos ORIGEM.md contêm URLs por revisão e hashes. Os JSON na pasta referencias preservam metadados consultados no GitHub. A escolha priorizou contas oficiais, projetos não arquivados na consulta e licenças identificáveis. Isso não equivale a auditoria de segurança.

## Portugol Studio

Repositório https://github.com/UNIVALI-LITE/Portugol-Studio/tree/5640a2e95de1c5d63c11f453c324812b4d6a8f6c . A pasta referencias/Portugol-Studio/ide/src/main/assets/ajuda inclui todos os 176 arquivos estáticos de ajuda dessa revisão, com 48 HTML e 77 exemplos .por. A pasta core inclui as duas gramáticas ANTLR e fontes das bibliotecas, com anotações usadas na documentação. A ajuda original depende da IDE para montar páginas dinâmicas e resolver caminhos. Leia os arquivos como referência. A revisão inclui LICENSE.md LGPL v3 e o README traz um selo GPL. Confira os avisos por arquivo.

O catálogo fontes.js registra caminhos, títulos e SHA-256. Para reconstruí-lo, python portugol.py baixa o arquivo original da revisão (~49 MB) e verifica seu hash. Também aceita um arquivo ZIP como argumento. O script não executa o projeto externo. Outros dialetos de Portugol não foram incluídos.

## Projetos de referência com materiais locais

| Projeto | Uso sugerido | Material |
|---|---|---|
| https://github.com/microsoft/vscode-extension-samples | exemplos de autocomplete | README e amostra de completions |
| https://github.com/nodejs/node | motor local | README, módulos e testes |
| https://github.com/microsoft/TypeScript | verificação de tipos | README |
| https://github.com/electron/electron | desktop | README e segurança |
| https://github.com/ollama/ollama | inferência local opcional | README e API |
| https://github.com/SAP/cloud-sdk-js | adaptador futuro | README |
| https://github.com/nodejs/docker-node | imagem para Node | README |

## Referências complementares online

- Python https://docs.python.org/pt-br/3/reference/
- R https://cran.r-project.org/manuals.html
- C++ https://isocpp.org/std/the-standard
- Java https://docs.oracle.com/en/java/javase/21/docs/specs/man/javac.html
- Rust https://doc.rust-lang.org/book/ e Tauri https://v2.tauri.app/start/
- React https://pt-br.react.dev/learn/typescript
- PostgreSQL https://www.postgresql.org/docs/current/
- SAP Java https://sap.github.io/cloud-sdk/docs/java/overview-cloud-sdk-for-java
- Mainframe https://www.ibm.com/products/zos-connect
- Ollama https://docs.ollama.com/api/generate e https://ollama.com/library/qwen2.5-coder:0.5b
- YAML https://yaml.org/spec/1.2.2/
- VS Code https://code.visualstudio.com/api/language-extensions/programmatic-language-features

O pacote inclui uma seleção de documentação externa, não cópias completas de todos os manuais. Os guias PDF são sínteses autorais de decisões do protótipo.
