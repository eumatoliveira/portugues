# Catálogo de Ecossistema — MCPs, APIs, Open Source, Webhooks, Hugging Face, GitHub e Stack Overflow

Curadoria inicial para complementar a linguagem **Português** (especialmente nas fases v0.5–v2.x). **Nenhuma** dessas ferramentas é dependência do compilador MVP (`compilador/` usa apenas 3 crates `unicode-*`).

> Política: toda entrada aqui vem de pesquisa direta nesta sessão ou do `prototipo-v0.5/FONTES.md`. Regras de licença e atribuição precisam ser conferidas antes de redistribuir código ou conteúdo.

## 1. MCPs (Model Context Protocol) — roadmap v0.6+ (assistente AI-native)

| Projeto | Link oficial | Papel no ecossistema Português | Licença / observação |
|---|---|---|---|
| `modelcontextprotocol/servers` | https://github.com/modelcontextprotocol/servers | Servidores de referência: `server-filesystem` (arquivos com allow-list), `mcp-server-fetch` (leitura de docs web) | Transição MIT → Apache-2.0; docs CC-BY-4.0 (conferir por servidor) |
| `modelcontextprotocol/rust-sdk` (`rmcp`) | https://github.com/modelcontextprotocol/rust-sdk | SDK oficial em Rust para expor `ptg` (diagnósticos, AST, tradução, docs) como servidor MCP via stdio ou Streamable HTTP (`tokio` + macros `#[tool]`/`#[prompt]`) | Conferir `LICENSE` do crate no `crates.io/crates/rmcp` |
| `@modelcontextprotocol/server-postgres` | https://github.com/modelcontextprotocol/servers | Referência histórica de inspeção de esquema e consultas **somente leitura** | ⚠️ Referência em transição/arquivada — validar alternativa mantida antes de adotar |

## 2. Open Source Rust (Compilador, Parser, LSP) — roadmap v0.6+

| Projeto | Papel possível | Nota |
|---|---|---|
| `tower-lsp` / `tower-lsp-server` | Servidor LSP assíncrono em Rust (diagnósticos `PTG-XXXX` já seguem o formato) | Referência para v0.6 |
| `lsp-server` | Loop JSON-RPC enxuto (ecossistema `rust-analyzer`) | Alternativa mais simples para v0.6 |
| `logos` | Lexer DFA rápido por macros | Alternativa futura ao lexer manual |
| `chumsky` | Combinador de parsers com recuperação de erros | Referência de design de diagnósticos |
| `tree-sitter` | Parsing incremental para destaque de sintaxe em editores | Roadmap v0.6+ (já citado no plano) |
| `oxc` / `swc` | Referências de compiladores JS/TS de alta performance em Rust | Estudo de arquitetura |

> Status de URLs exatas dos repositórios acima: ⚠️ nomes de projeto/crate confirmados em busca; revisar `Cargo.toml` e `LICENSE` ao adotar na v0.6.

## 3. Hugging Face — modelos leves/quantizados e RAG multilíngue (roadmap v0.6+)

| Modelo / Família | Uso previsto | Licença | Nota de hardware |
|---|---|---|---|
| `Qwen2.5-Coder` (0.5B / 1.5B, GGUF) | Assistente local opcional (sugerir frases válidas `.ptg`, explicar erros) via Ollama / `llama.cpp` | Conferir card oficial no HF antes de redistribuir | ❌ **NÃO CONFIRMADO** consumo real de VRAM/RAM — medir no hardware do usuário |
| `SmolLM2` (135M / 360M / 1.7B) | Modelo compacto generalista para testes em hardware muito modesto | Conferir card oficial no HF | ❌ Idem — medir antes de fixar requisito |
| `intfloat/multilingual-e5-small` (~118M, 384d, máx. 512 tokens) | Embeddings multilíngues (PT/EN/ES) leves para RAG sobre `conhecimento/` (exige prefixos `query:` / `passage:`) | MIT | Opção leve para CPU/GPU modesta |
| `BAAI/bge-m3` (~567M, 1024d, até 8192 tokens) | Busca híbrida (densa + lexical/esparsa + multi-vetor) para docs longas | MIT | Mais pesado; usar se houver folga de memória |

Motores locais recomendados para rodar GGUF: **Ollama** (https://ollama.com — já referenciado no `prototipo-v0.5/FONTES.md`) e **`llama.cpp`**.

## 4. APIs e Webhooks (roadmap v0.5+ — backend e integrações)

| Padrão / API | Link oficial | Uso previsto |
|---|---|---|
| **Standard Webhooks** (Svix + comunidade) | https://www.standardwebhooks.com/ | Padrão de webhooks assinados (`webhook-id`, `webhook-timestamp`, `webhook-signature` HMAC-SHA256 com prefixo `whsec_`) para gerar templates seguros no destino `backend` |
| **OpenAPI 3.1** (`webhooks` de topo) | ⚠️ confirmar URL da spec `spec.openapis.org` ao implementar | Descrever rotas HTTP e webhooks enviados pelo backend gerado em Português |
| **GitHub Webhooks & REST API** | https://docs.github.com/en/webhooks · https://docs.github.com/en/rest/repos/webhooks · https://docs.github.com/en/rest/orgs/webhooks · https://docs.github.com/en/rest/apps/webhooks | Automação de CI, issues e sincronização de repositórios (`@octokit/webhooks` / `octokit/openapi-webhooks`) |
| **Stack Exchange / Stack Overflow API** | https://api.stackexchange.com/docs | Busca controlada de referências secundárias; **exige atribuição CC BY-SA** e link da origem em todo conteúdo exibido ou arquivado |

## 5. Como estes recursos entram no sistema (sem virar bagunça)

1. **MVP atual (v0.1–v0.3):** nenhum MCP, webhook ou modelo é acoplado. O compilador `ptg` roda 100% offline em CPU.
2. **v0.5 (Backend/Dados):** templates de webhooks seguindo Standard Webhooks + contratos OpenAPI 3.1 + pacotes `ptg pacote`.
3. **v0.6 (Editor/RAG/MCP):** expor `ptg` como servidor MCP via `rmcp` (diagnósticos, verificação, tradução), indexar `conhecimento/` com `intfloat/multilingual-e5-small` (ou `bge-m3` se houver memória) e plugar LLM local quantizado sob demanda via Ollama/`llama.cpp`.
4. **Curadoria obrigatória:** GitHub e Stack Overflow entram apenas em `conhecimento/externas/` como referência secundária, com URL, data, licença (ex.: CC BY-SA) e **teste automatizado** validando o exemplo.
