# Fontes oficiais verificadas

Registro das afirmações técnicas usadas nesta especificação e no roadmap, seguindo a política anti-alucinação do projeto.

| Fato | Fonte | Status |
|---|---|---|
| Identificadores seguem `XID_Start`/`XID_Continue` (UAX #31, Unicode 18.0.0, rev. 45) | https://www.unicode.org/reports/tr31/ | ✅ verificado |
| Detecção de confusáveis via função `skeleton` (UTS #39, 18.0.0, rev. 34) | https://www.unicode.org/reports/tr39/ | ✅ verificado |
| ECMAScript aceita `ID_Start`/`ID_Continue` (Unicode) e define 38 `ReservedWord` (§12.7.2) | https://tc39.es/ecma262/ | ✅ verificado |
| `.mjs` sempre é interpretado como ES module no Node.js | https://nodejs.org/api/esm.html | ✅ verificado |
| Source map padrão ECMA-426 e comentário `//# sourceMappingURL=` | https://tc39.es/ecma426/ | ✅ verificado |
| Crates: `unicode-ident 1.0.27`, `unicode-normalization 0.1.26`, `unicode-security 0.1.3` | https://crates.io/ / https://docs.rs/ | ✅ verificado |
| Rust Reference: identificadores normalizados em NFC | https://doc.rust-lang.org/reference/identifiers.html | ✅ verificado |
| Descida recursiva e Pratt parsing | https://craftinginterpreters.com/ | ⚠️ reverificar (idem) |
| Interface `Diagnostic` e `DiagnosticSeverity` 1–4 (LSP 3.17) | https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/ | ⚠️ reverificar (idem) |
| MCP 2026-07-28: `server/discover`, `_meta` com versão e capacidades, erros `-32022` e `-32602` | https://modelcontextprotocol.io/specification/2026-07-28 | ✅ verificado |
| `node:sqlite` disponível sem opção extra desde o Node.js 22.13 | https://nodejs.org/api/sqlite.html | ✅ verificado |
| Cabeçalho `x-hub-signature-256` com HMAC-SHA256 | https://docs.github.com/en/webhooks/using-webhooks/validating-webhook-deliveries | ✅ verificado (o teste usa o exemplo oficial) |
| Estado com palavra além da cor (painel) | https://vercel.com/geist/status-dot | ✅ verificado |
| Edição visual de tabelas (painel) | https://supabase.com/docs/guides/database/tables | ✅ verificado |
| `DatabaseSync` virou um nome antigo de `Database` (DEP0210) | https://nodejs.org/api/deprecations.html | ✅ verificado |
| `VACUUM INTO` copia o banco em uso; diário antigo pode estragar o banco | https://sqlite.org/lang_vacuum.html, https://sqlite.org/howtocorrupt.html | ✅ verificado |
| Webhook: responder em 10 segundos e reconhecer entregas repetidas | https://docs.github.com/en/webhooks/using-webhooks/best-practices-for-using-webhooks | ✅ verificado |
| 307 e 308 mantêm o método do pedido; 503 com `retry-after` | https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Redirections | ✅ verificado |
| `base-uri` e `form-action` não herdam de `default-src` | https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CSP | ✅ verificado |
| Compose: `env_file` com `required`; `environment` vale mais | https://docs.docker.com/reference/compose-file/container-spec/ | ✅ verificado (arquivo validado; contêiner não testado) |
| CI: permissão só de leitura e tempo máximo | https://docs.github.com/en/actions/reference/security/secure-use | ✅ verificado (não executado no GitHub) |
| Área de clique de 24 × 24 px (WCAG 2.2, 2.5.8) | https://www.w3.org/TR/WCAG22/ | ✅ verificado (medido no painel) |
| Rust 1.75 como versão mínima | https://doc.rust-lang.org/cargo/reference/rust-version.html | ⚠️ não testado nessa versão, só no Rust 1.100 |

## De onde vem a escrita simples

| Ideia | Fonte lida | O que foi aproveitado |
|---|---|---|
| Nome criado com `=`, erro ao usar nome sem valor, blocos por recuo, `{nome}` no texto | https://docs.python.org/3/tutorial/, https://docs.python.org/3/reference/ | As quatro ideias |
| Um jeito claro de fazer; erros nunca em silêncio | https://peps.python.org/pep-0020/ | Critério para decidir |
| Palavras `escreva`, `leia`, `se`, `senao`, `enquanto` | Ajuda do Portugol Webstudio: https://github.com/dgadelha/Portugol-Webstudio | As palavras. Ficaram de fora chaves, tipos e `programa` |

São escolhas deste projeto, sem fonte: chamadas sem parênteses, `repita 3 vezes`, `leia número` e `=` para comparar em `se`. Elas ainda não foram testadas com pessoas. O site do VisuAlg não abriu e não foi lido.

## De onde vem a inteligência artificial

| Decisão | Fonte lida |
|---|---|
| Criar, treinar, prever e medir; nunca medir com dados do treino | https://scikit-learn.org/stable/getting_started.html, https://scikit-learn.org/stable/common_pitfalls.html |
| Árvores, floresta, mínimos quadrados, k-means++, R² | https://scikit-learn.org/stable/modules/ (`tree`, `ensemble`, `linear_model`, `clustering`, `model_evaluation`, `cross_validation`, `preprocessing`) |
| CSV com aspas | https://www.rfc-editor.org/rfc/rfc4180.txt |
| Linhas de conjuntos públicos | https://huggingface.co/docs/dataset-viewer/rows, https://huggingface.co/docs/dataset-viewer/splits |
| `/chat/completions` e `/embeddings` | https://docs.ollama.com/api/openai-compatibility, https://developers.openai.com/api/reference/resources/chat |
| OpenRouter: endereço, `data_collection` e `zdr` | https://openrouter.ai/docs/quickstart, https://openrouter.ai/docs/features/provider-routing |
| OpenCode: comando `run`, permissões e endereço com chave | https://opencode.ai/docs/cli/, https://opencode.ai/docs/permissions/, https://opencode.ai/docs/zen/ e `opencode run --help` (2.5.1) |
| Codex: `exec` sem gravar e só leitura, conta do ChatGPT | https://developers.openai.com/codex/noninteractive, https://developers.openai.com/codex/auth e `codex exec --help` (0.130.0) |
| Claude e Gemini no formato da OpenAI | https://platform.claude.com/docs/en/api/openai-sdk, https://ai.google.dev/gemini-api/docs/openai |
| A assinatura Claude não pode ser usada por outros programas | https://code.claude.com/docs/en/legal-and-compliance |
| Ollama: local por padrão e modelos na nuvem | https://docs.ollama.com/faq |
| Procurar textos antes de perguntar (RAG) | https://docs.langchain.com/oss/python/langchain/rag |

Também foram lidas páginas de introdução de PyTorch, Keras, XGBoost e NumPy, mas nada delas está dentro da linguagem. **Não foram lidos:** Julia, CUDA, JAX, TensorFlow, MLX, LightGBM, CatBoost, Polars, CrewAI, AutoGen, LangGraph, LlamaIndex, OpenCV, YOLO, spaCy, NLTK, Pinecone, Milvus, Chroma, Weights & Biases e DVC.

`pergunte` foi testado com um modelo real no computador (Gemma, pelo `llama-server`) e com servidores falsos. OpenCode 2.5.1 e Codex 0.130.0 foram testados no Windows contra uma IA falsa, para ver o que enviam: com o bloqueio, o OpenCode manda só a pergunta e nenhuma ferramenta; o Codex mantém `view_image`, `update_plan` e `request_user_input`. **Não foram testados com uma conta real:** OpenRouter, OpenCode Zen, OpenAI, Claude, Gemini e as assinaturas.

## De onde vem o trabalho com dados

| Decisão | Fonte lida |
|---|---|
| Marcas de valor vazio, resumo, união e grupos | https://pandas.pydata.org/docs/reference/ (`read_csv`, `describe`, `merge`, `groupby`) |
| Nomes simples para cada ação da tabela | https://dplyr.tidyverse.org/, https://tidyr.tidyverse.org/ |
| `compare`: teste t de Welch | https://docs.scipy.org/doc/scipy/reference/generated/scipy.stats.ttest_ind.html e a ajuda de `t.test` do R |
| 25%, 50% e 75% (tipo 7) e correlação | Ajuda de `quantile` do R e https://docs.scipy.org/doc/scipy/reference/generated/scipy.stats.pearsonr.html |
| `rode`: opções do Python e `.venv` | https://docs.python.org/3/using/cmdline.html, https://docs.python.org/3/library/venv.html |
| Tela em passos, com o código à vista | https://research.google.com/colaboratory/faq.html, LLaMA-Factory e Orange |
| Busca de conjuntos públicos | https://huggingface.co/docs/hub/api |
| População e estados | https://api.worldbank.org/v2/ e https://servicodados.ibge.gov.br/api/v1/localidades/estados (respostas conferidas; a página de documentação do IBGE não abriu) |

A tela não treina modelos de linguagem, ao contrário do LLaMA-Factory, e não usa o Google Colab: tudo roda no computador. Os resultados de `compare` foram conferidos com uma conta independente em Python. O pandas foi testado no Windows. SciPy, statsmodels e scikit-learn não foram testados com `rode`. O R é testado só no GitHub, em Linux.

## De onde vêm as funções do painel

| Função | Documentação lida |
|---|---|
| Versões, variáveis, agenda, histórico, registros | https://vercel.com/docs |
| Tabelas, SQL salvo, conselhos, funções | https://supabase.com/docs |
| Alertas, conferência de saúde, cópia diária | https://docs.aws.amazon.com/, https://docs.cloud.google.com/, https://learn.microsoft.com/azure/ |
| Redirecionamentos, página de erro, espaço em disco | https://docs.cpanel.net/ |

Ficaram de fora as funções que dependem de uma nuvem: domínios, DNS, SSL, e-mail, cobrança, regiões, equipes e proteção contra ataques.
