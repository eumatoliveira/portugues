# Catálogo do ecossistema

Ferramentas, dados e documentações que podem complementar a linguagem **Português**.

- **Conferido em 2026-12-24.** Licença e manutenção vieram das APIs do GitHub, do Docker Hub e do Hugging Face. A licença deve ser relida antes de redistribuir algo.
- **Nada aqui é obrigatório.** O compilador continua funcionando sem internet, sem GPU e sem IA.
- **"API sem licença"** quer dizer que a API não identificou a licença. Leia o arquivo `LICENSE` do projeto.

## Por onde começar

| Necessidade | Escolha | Motivo |
|---|---|---|
| Assistente que lê erros do `ptg` | Servidor MCP próprio | Reaproveita o compilador, sem dependências |
| IA local em placa de 8 GB | Ollama + `Qwen2.5-Coder-1.5B` ou `7B` | Apache-2.0; a de 3B tem outra licença |
| Análise de dados | DuckDB | Um arquivo só, sem servidor |
| Dados em português para treino | Corpus Carolina | CC-BY-4.0, uso claro |
| IoT | MQTT + Mosquitto | Padrão aberto; o destino `backend` já gera JavaScript |

## 1. MCP (Model Context Protocol)

Especificação atual: [2026-07-28](https://modelcontextprotocol.io/specification/2026-07-28). Ela não usa mais o `initialize`; clientes antigos ainda usam.

| Projeto | Licença | Uso |
|---|---|---|
| [modelcontextprotocol/servers](https://github.com/modelcontextprotocol/servers) | API sem licença | Servidores de referência |
| [modelcontextprotocol/rust-sdk](https://github.com/modelcontextprotocol/rust-sdk) | API sem licença | SDK em Rust (`rmcp`) |
| [modelcontextprotocol/typescript-sdk](https://github.com/modelcontextprotocol/typescript-sdk) | API sem licença | SDK em TypeScript |
| [github/github-mcp-server](https://github.com/github/github-mcp-server) | MIT | Issues, PRs e código. Use `GITHUB_READ_ONLY=1` |
| [microsoft/playwright-mcp](https://github.com/microsoft/playwright-mcp) | Apache-2.0 | Testar o destino `web` no navegador |
| [upstash/context7](https://github.com/upstash/context7) | MIT | Documentação de bibliotecas |
| [crystaldba/postgres-mcp](https://github.com/crystaldba/postgres-mcp) | MIT | PostgreSQL |
| [googleapis/mcp-toolbox](https://github.com/googleapis/mcp-toolbox) | Apache-2.0 | Vários bancos de dados |
| [Kaggle MCP](https://www.kaggle.com/docs/mcp) | Serviço | Servidor oficial do Kaggle |

⚠️ [servers-archived](https://github.com/modelcontextprotocol/servers-archived) está arquivado. O antigo servidor de PostgreSQL está lá: não adote.

## 2. Imagens Docker

| Imagem | Tamanho comprimido | Uso |
|---|---|---|
| `node:24-bookworm-slim` | 81 MB | Executar o código gerado |
| `rust:1-slim-bookworm` | 322 MB | Compilar o `ptg` |
| `debian:bookworm-slim` | 28 MB | Imagem final mínima |
| `caddy:2-alpine` | 24 MB | Servir o destino `web` |
| `postgres:18-bookworm` | 163 MB | Banco de dados |
| `pgvector/pgvector:pg18` | 173 MB | PostgreSQL com busca vetorial |
| `qdrant/qdrant` | 75 MB | Busca vetorial dedicada |
| `ollama/ollama` | 3,5 GB | Modelos locais |

Em produção, fixe a versão ou o digest. Não use `latest`.

## 3. Modelos de linguagem

| Modelo | Parâmetros | Licença |
|---|---|---|
| [Qwen2.5-Coder-1.5B-Instruct](https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct) | 1,5 B | Apache-2.0 |
| [Qwen2.5-Coder-7B-Instruct](https://huggingface.co/Qwen/Qwen2.5-Coder-7B-Instruct) | 7,6 B | Apache-2.0 |
| [Qwen3.5-4B](https://huggingface.co/Qwen/Qwen3.5-4B) | 4,7 B | Apache-2.0 |
| [SmolLM3-3B](https://huggingface.co/HuggingFaceTB/SmolLM3-3B) | 3,1 B | Apache-2.0 |
| [Phi-4-mini-instruct](https://huggingface.co/microsoft/Phi-4-mini-instruct) | 3,8 B | MIT |
| [multilingual-e5-small](https://huggingface.co/intfloat/multilingual-e5-small) (busca) | 0,12 B | MIT |
| [bge-m3](https://huggingface.co/BAAI/bge-m3) (busca) | — | MIT |

⚠️ `Qwen2.5-Coder-3B` usa licença própria (`other`). Consumo de memória ainda **não foi medido** neste projeto.

## 4. Frameworks de LLM

| Projeto | Licença | Quando usar |
|---|---|---|
| [ollama](https://github.com/ollama/ollama) · [llama.cpp](https://github.com/ggml-org/llama.cpp) | MIT | Rodar modelos no próprio computador |
| [vLLM](https://github.com/vllm-project/vllm) | Apache-2.0 | Servidor com muitos usuários |
| [LlamaIndex](https://github.com/run-llama/llama_index) | MIT | Perguntas sobre documentos |
| [Haystack](https://github.com/deepset-ai/haystack) | Apache-2.0 | Fluxos de busca auditáveis |
| [LangGraph](https://github.com/langchain-ai/langgraph) | MIT | Agentes com etapas e estado |
| [Pydantic AI](https://github.com/pydantic/pydantic-ai) | MIT | Respostas com formato validado |

## 5. Kaggle e dados

| Recurso | Licença | Uso |
|---|---|---|
| [kaggle-cli](https://github.com/Kaggle/kaggle-cli) · [documentação](https://www.kaggle.com/docs/api) | Apache-2.0 | Buscar e baixar datasets |
| [kagglehub](https://github.com/Kaggle/kagglehub) | Apache-2.0 | Baixar dados e modelos em Python |
| [datasets](https://github.com/huggingface/datasets) | Apache-2.0 | Dados do Hugging Face |
| [dados.gov.br](https://dados.gov.br/) | Varia | Dados públicos do Brasil |

O token do Kaggle é uma senha: guarde em variável de ambiente, nunca no repositório. Cada dataset do Kaggle tem a sua licença.

### Textos em português para treino

| Dataset | Licença | Situação |
|---|---|---|
| [Corpus Carolina](https://huggingface.co/datasets/carolina-c4ai/corpus-carolina) | CC-BY-4.0 | ✅ Exige crédito |
| [FineWeb-2](https://huggingface.co/datasets/HuggingFaceFW/fineweb-2) | ODC-BY | ✅ Exige crédito |
| [Aya](https://huggingface.co/datasets/CohereLabs/aya_dataset) | Apache-2.0 | ✅ Instruções em vários idiomas |
| [Wikipedia](https://huggingface.co/datasets/wikimedia/wikipedia) | CC-BY-SA-3.0 / GFDL | ⚠️ Exige crédito e mesma licença |
| [ultra-alpaca-ptbr](https://huggingface.co/datasets/recogna-nlp/ultra-alpaca-ptbr) | MIT | ⚠️ Confira a origem dos textos |
| [GigaVerbo](https://huggingface.co/datasets/TucanoBR/GigaVerbo) | `other` | ⚠️ Mistura fontes: leia os termos |
| [LegalPT](https://huggingface.co/datasets/eduagarcia/LegalPT_dedup) · [CulturaX](https://huggingface.co/datasets/uonlp/CulturaX) | Não declarada na API | ❌ Não usar antes de esclarecer |

Dados de pessoas neurodivergentes são dados de saúde, sensíveis pela LGPD. Não colete nem treine com eles sem consentimento e orientação ética.

## 6. Treinamento de LLMs

| Projeto | Licença | Uso |
|---|---|---|
| [transformers](https://github.com/huggingface/transformers) | Apache-2.0 | Base para carregar e treinar |
| [PEFT](https://github.com/huggingface/peft) | Apache-2.0 | Ajuste leve (LoRA) |
| [TRL](https://github.com/huggingface/trl) | Apache-2.0 | Ajuste com instruções e preferências |
| [Unsloth](https://github.com/unslothai/unsloth) | Apache-2.0 | Ajuste com pouca memória de vídeo |
| [Axolotl](https://github.com/axolotl-ai-cloud/axolotl) · [LlamaFactory](https://github.com/hiyouga/LlamaFactory) | Apache-2.0 | Treino por arquivo de configuração |
| [lm-evaluation-harness](https://github.com/EleutherAI/lm-evaluation-harness) | MIT | Medir antes e depois |

Ordem recomendada: 1) criar um teste de avaliação com exemplos `.ptg`; 2) tentar busca nos documentos (RAG); 3) só treinar se o teste mostrar que falta algo. O próprio `ptg verificar` serve para conferir se o código sugerido é válido.

## 7. Big data e data lake

| Projeto | Licença | Quando usar |
|---|---|---|
| [DuckDB](https://github.com/duckdb/duckdb) | MIT | Um computador: comece aqui |
| [DuckDB-Wasm](https://github.com/duckdb/duckdb-wasm) | MIT | Análise dentro do navegador |
| [Polars](https://github.com/pola-rs/polars) · [Arrow](https://github.com/apache/arrow) | MIT · Apache-2.0 | Tabelas grandes em memória |
| [Spark](https://github.com/apache/spark) · [Trino](https://github.com/trinodb/trino) | Apache-2.0 | Várias máquinas |
| [Kafka](https://github.com/apache/kafka) · [Flink](https://github.com/apache/flink) | Apache-2.0 | Eventos em tempo real |
| [Airflow](https://github.com/apache/airflow) | Apache-2.0 | Agendar etapas |
| [Iceberg](https://github.com/apache/iceberg) · [Delta Lake](https://github.com/delta-io/delta) | Apache-2.0 | Formato das tabelas do data lake |
| [SeaweedFS](https://github.com/seaweedfs/seaweedfs) · [RustFS](https://github.com/rustfs/rustfs) | Apache-2.0 | Armazenar arquivos no padrão S3 |

⚠️ [MinIO](https://github.com/minio/minio) está **arquivado** e é AGPL-3.0: não adote em projeto novo.

## 8. IoT

O `ptg` gera JavaScript. Por isso, o caminho mais curto é o destino `backend` em um Raspberry Pi ou gateway com Node.js.

| Projeto | Licença | Uso |
|---|---|---|
| [MQTT 5.0](https://docs.oasis-open.org/mqtt/mqtt/v5.0/mqtt-v5.0.html) | Padrão OASIS | Protocolo de mensagens |
| [Mosquitto](https://github.com/eclipse-mosquitto/mosquitto) | API sem licença | Servidor MQTT |
| [MQTT.js](https://github.com/mqttjs/MQTT.js) | API sem licença | Cliente para Node.js e navegador |
| [Node-RED](https://github.com/node-red/node-red) | Apache-2.0 | Fluxos visuais, bom para iniciantes |
| [Espruino](https://www.espruino.com/ESP32) | API sem licença | JavaScript dentro do ESP32 |
| [Moddable](https://github.com/Moddable-OpenSource/moddable) | API sem licença | JavaScript embarcado |
| [ESP-IDF](https://github.com/espressif/esp-idf) · [esp-hal](https://github.com/esp-rs/esp-hal) · [Embassy](https://github.com/embassy-rs/embassy) | Apache-2.0 | Destino nativo, no futuro |
| [Zephyr](https://github.com/zephyrproject-rtos/zephyr) | Apache-2.0 | Sistema de tempo real |
| [Arduino CLI](https://github.com/arduino/arduino-cli) | GPL-3.0 | Usar como programa externo, sem copiar código |

❌ Ainda não testado: rodar o código gerado pelo `ptg` em Espruino ou Moddable.

## 9. GPU NVIDIA

| Recurso | Licença | Uso |
|---|---|---|
| [Documentação CUDA](https://docs.nvidia.com/cuda/) | Proprietário | Base oficial |
| [LLVM NVPTX](https://llvm.org/docs/NVPTXUsage.html) · [NVVM IR](https://docs.nvidia.com/cuda/nvvm-ir-spec/index.html) | — | Gerar código de GPU direto do compilador |
| [cuda-python](https://github.com/NVIDIA/cuda-python) · [CuPy](https://github.com/cupy/cupy) · [Warp](https://github.com/NVIDIA/warp) | Apache-2.0 · MIT · Apache-2.0 | GPU com Python |
| [cuDF](https://github.com/NVIDIA/cudf) | Apache-2.0 | Tabelas na GPU |
| [Rust-CUDA](https://github.com/Rust-GPU/rust-cuda) | Apache-2.0 | GPU com Rust |
| [Container Toolkit](https://docs.nvidia.com/datacenter/cloud-native/container-toolkit/latest/install-guide.html) | Apache-2.0 | GPU dentro do Docker |
| [WebGPU](https://www.w3.org/TR/webgpu/) · [wgpu](https://github.com/gfx-rs/wgpu) | Padrão W3C · Apache-2.0 | GPU de qualquer marca, também no navegador |

Recomendação: se a linguagem ganhar GPU, comece por **WebGPU**. Ele combina com o JavaScript que já geramos e não prende o aluno a uma marca. CUDA fica como pesquisa.

## 10. Servidores e nuvens

| Projeto | Licença | Uso |
|---|---|---|
| [Node.js HTTP](https://nodejs.org/api/http.html) | — | Base do destino `backend` |
| [Hono](https://github.com/honojs/hono) · [Fastify](https://github.com/fastify/fastify) | MIT | Rotas e APIs |
| [Caddy](https://github.com/caddyserver/caddy) · [nginx](https://github.com/nginx/nginx) | Apache-2.0 · BSD-2 | Servidor web e HTTPS |
| [Coolify](https://github.com/coollabsio/coolify) | Apache-2.0 | Publicar no próprio servidor |
| [OpenTofu](https://github.com/opentofu/opentofu) | MPL-2.0 | Criar infraestrutura por arquivo |

| Nuvem | Documentação oficial | MCP oficial |
|---|---|---|
| AWS | https://docs.aws.amazon.com/ | [awslabs/mcp](https://github.com/awslabs/mcp) |
| Google Cloud | https://docs.cloud.google.com/mcp/overview | [google/mcp](https://github.com/google/mcp) |
| Azure | https://learn.microsoft.com/azure/ | [microsoft/mcp](https://github.com/microsoft/mcp) |
| Cloudflare | https://developers.cloudflare.com/ | [mcp-server-cloudflare](https://github.com/cloudflare/mcp-server-cloudflare) |
| Oracle Cloud | https://docs.oracle.com/en-us/iaas/Content/home.htm | Não pesquisado |

⚠️ `Azure/azure-mcp` está arquivado; use `microsoft/mcp`. Um MCP de nuvem pode criar recursos pagos: comece com permissão só de leitura.

## 11. APIs e webhooks

| Padrão | Uso |
|---|---|
| [Standard Webhooks](https://github.com/standard-webhooks/standard-webhooks) (Apache-2.0) | Assinar e validar: `webhook-id`, `webhook-timestamp`, `webhook-signature` |
| [OpenAPI](https://spec.openapis.org/oas/) (3.2.1 é a mais nova publicada) | Descrever rotas e webhooks |
| [GitHub Webhooks](https://docs.github.com/en/webhooks) | Reagir a eventos do repositório |
| [Stack Exchange API](https://api.stackexchange.com/docs) | Referência secundária, com crédito CC BY-SA |

## 12. Editor e acessibilidade

| Recurso | Licença | Uso |
|---|---|---|
| [tower-lsp-server](https://github.com/tower-lsp-community/tower-lsp-server) | Apache-2.0 | Erros ao vivo no editor |
| [tree-sitter](https://github.com/tree-sitter/tree-sitter) | MIT | Cores e estrutura do código |
| [W3C: conteúdo para pessoas com deficiência cognitiva](https://www.w3.org/TR/coga-usable/) | Nota W3C | Guia para mensagens e telas |

O guia do W3C trata de conteúdo web. Não encontramos nele um estudo sobre programadores neurodivergentes; essa é uma pergunta que este projeto pode investigar.
