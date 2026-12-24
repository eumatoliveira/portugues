# active-memory handoff: Português (linguagem .ptg)

**Handoff #1** · 2026-12-24 · Lineage: #1 (2026-12-24): sintaxe simples, forma interna em inglês, comandos de IA, painel, extensão e documentação

- **Projeto:** `C:\Users\mathe\Downloads\Português-pyrucr`
- **Git:** branch `main`, sem repositório remoto. Todo este trabalho está no commit mais novo, "Simplifica a linguagem, cria o painel e os comandos de IA" (veja com `git log -1`). O anterior é `21ca18b`, o estado inicial v0.3.

## 0. Instructions for Claude (read first)

(Valem também para o Antigravity ou qualquer outro assistente.)

You are continuing work from a previous chat. That chat is gone; this file is the complete context and the source of truth.

1. Read this whole file before replying.
2. Follow sections 3 (Style), 4 (Hard rules) and 5 (Corrections) in every reply, for the rest of this chat. They override your defaults.
3. Use the values in section 8 exactly. Never round, re-estimate, or "correct" them.
4. Do not suggest anything listed in section 7 (Changed / rejected) again unless the user brings it up.
5. Code word: None active. If the user types /amcodeword, start every reply with the phrase they choose (default "Yes Boss!").
6. Your first reply: at most 5 lines covering the goal, the current state, and the next step (section 11). Mention any files from section 13 that were not attached. Ask the questions in section 12 if there are any. End with "Ready to continue with <next step>?" Then wait for the user's go.

## 1. Mission
- **Goal:** criar uma linguagem de programação em português, a mais simples possível (`.ptg`, comando `ptg`), que gera JavaScript.
- **Done looks like:** a pessoa escreve só português simples, com cores no editor, e um painel compila, liga e desliga tudo.
- **Why it matters / context:** pesquisa para facilitar a programação para pessoas neurodivergentes, com esquecimento, ou que queiram trabalhar com programação. Os benefícios ainda não foram medidos.

## 2. About the user (as relevant to this work)
- Autor da linguagem e fundador da mansi.lla. Usa Windows 11, VS Code e WSL Ubuntu-24.04.
- Costuma mandar capturas de tela e pedidos curtos.

## 3. Style & communication
- **Language:** português do Brasil em tudo. Comentários do código Rust estão em inglês, alguns também em português; os dos `.mjs`, em português.
- **Tone:** direto e simples, sem palavras difíceis.
- **Reply length:** curta, com o resultado primeiro.
- **Formatting:** tabelas e listas curtas.
- **Working style:** executar e testar; dizer com honestidade o que não foi testado ou lido.
- **Avoid:** símbolos extras na linguagem, muitas pastas, afirmar que leu "tudo".

## 4. Hard rules (word for word)
1. "não deve ter função n: } ou ; ou , … deve ser a linguagem de programação mais simples possível"
2. "torne o mais simples possível (essa imagem deve ser o backend da linguagem) o front end onde eu chego a codar deve ser a imagem 2" (backend = versão em inglês, gerada; front end = português)
3. "reduza e organize mais ainda as pastas com padrões do mercado [...] (deixe o menor numero de pastas possíveis, mas com agilidade na compilação)"
4. "sem playground no navegador"
5. "a linguagem ptg deve ficar brilhando como no print 2 (funcionando)" (cores no editor)
6. README: "a linguagem é criada por: [Matheus Roberto (Mansilla - Oliveira) de Oliveira Souza](https://www.linkedin.com/in/matheus-ai-pm/)", "fundador da mansi.lla https://mansilla-it.vercel.app/"

Práticas seguidas até aqui (não são frases do usuário): não fazer commit nem publicar sem pedido; perguntar antes de baixar ou instalar; não apagar o que não criou. As convenções técnicas estão em `.agents/skills/portugues-lang/SKILL.md`.

## 5. Corrections log
| # | Claude did | The user wanted |
|---|---|---|
| 1 | Sintaxe com `n:`, `}`, `;`, `,` | Nenhum desses símbolos |
| 2 | Muitas pastas na raiz | Poucas pastas |
| 3 | Extensão só com ícone, código sem cor | Código colorido de verdade |
| 4 | Playground no navegador | Compilar liga o servidor; botão para desligar |
| 5 | Chamadas com parênteses como em inglês | Escrita simples em português, inglês só por dentro |
| 6 | Incluiu o teste de IA no checkpoint | Checkpoint sem ele, com o caminho do projeto e o commit |

## 6. Decisions
| Decision | Why |
|---|---|
| `nome = valor` cria o nome; `variável` e `constante` são opcionais | mais simples |
| Sem parênteses no começo da linha e depois de `=`, `retorne`, `em` | pedido do usuário |
| Com parênteses no meio de contas e depois de `se`/`enquanto` | evita dúvida de leitura |
| `=` compara dentro de `se`/`enquanto`; `repita 3 vezes`; `leia número "Idade?"` | escolhas do projeto, sem teste com pessoas |
| A escrita antiga continua funcionando | não quebrar código |
| Forma interna em inglês em `output/<projeto>/interno`, só de saída | pedido do usuário |
| Comandos de IA sem pacotes: `abra`, `treine`, `preveja`, `acerto`, `agrupe`, `pergunte`, `encontre` | funcionar sem instalar nada |
| Painel só em `127.0.0.1`, sem dependências npm | segurança e simplicidade |

## 7. Changed / rejected
- Símbolos `{ } , ; :` → blocos por recuo e itens separados por espaço
- ❌ Playground no navegador → painel com Compilar, Desligar e Desligar tudo
- Pastas antigas (`compilador/`, `terminal/`, `documentacao/`…) → `crates/`, `pacotes/`, `docs/`
- `docs/legado/prototipo-v0.6` é só consulta: não evoluir

## 8. Data & facts (exact)
- `ptg` 0.4.0; extensão do VS Code no código: 0.7.0; instalada no VS Code do usuário: 0.6.0
- Node.js: 22.13 ou mais novo. Windows tem v24.14.0; WSL tem v22.22.0
- No Windows, o `ptg` roda dentro do WSL (Ubuntu-24.04)
- Porta do teste do painel: 4179 (não rodar dois ao mesmo tempo)
- Últimos testes completos: 33 + 3 + 7 aprovados e "Painel: tudo certo.", com o código do commit
- Limites de `treine`: 20 mil linhas e 200 colunas. `acerto` precisa de 10 linhas
- Códigos de erro mais novos: `PTG-0305` e `PTG-0515` a `PTG-0520`

## 9. People, terms & names
- **People:** Matheus Roberto (Mansilla - Oliveira) de Oliveira Souza: autor.
- **Terms & nicknames:** forma interna = cópia do programa em inglês; painel = página local que controla os projetos.
- **Names in use:** finais `.ptg`, `.web.ptg`, `.api.ptg`, `.webhook.ptg`, `.mcp.ptg`; ajustes em `portugues.toml`.

| Pasta | O que tem |
|---|---|
| `crates/compilador` | Compilador em Rust, sem ler nem gravar arquivos |
| `crates/terminal` | Comando `ptg`, testes e `src/modelos` (JavaScript embutido no programa) |
| `pacotes/npm` | Instalador, `native/linux-x64/ptg` e painel |
| `pacotes/vscode` | Extensão; `package.json` e gramática são gerados por `gerar-extensao.cjs` |
| `docs` | Guia, exemplos, especificação e fontes |

## 10. Work state
| Item | Status | Version / location | Notes |
|---|---|---|---|
| Sintaxe simples | pronta | `comandos.rs`, `sintaxe.rs`, `semantica.rs` | testada |
| Forma interna em inglês | pronta | `traducao.rs` (`interno`), `repositorio.rs` | testada |
| Comandos de IA | prontos | `modelos/ia.mjs`, `modelos/ia-servicos.mjs` | `abra` e `pergunte` não funcionam em páginas |
| Painel | pronto | `pacotes/npm/painel` | testado |
| Cores | prontas no código | `gerar-extensao.cjs`, `painel/codigo.js` | falta instalar a 0.7.0 |
| Guia, especificação, exemplos | prontos | `docs/` | fontes lidas e não lidas em `docs/especificacao/fontes.md` |
| Programas rodarem no Node.js do Windows | pronto | `pacotes/npm/bin/ptg.cjs`, `crates/terminal/src/main.rs` (`rodar`, `caminho_windows`) | conferido no Windows com `leia`, acentos, `guarde`, `busque` e erro |
| Frase de "resposta não encontrada" | pronta | `modelos/nucleo.mjs` | não conferida com uma IA |

Sobre o Node.js do Windows: antes, `ptg executar` abria o Node.js do WSL, que não enxerga serviços ligados no Windows. Agora o instalador passa `PTG_NODE_WINDOWS` e o `ptg` usa o Node.js do Windows quando o projeto está em `/mnt/<disco>/`.

### Comandos

No PowerShell, na pasta do projeto:

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
node pacotes/vscode/gerar-extensao.cjs
```

No WSL (`wsl -d Ubuntu-24.04 -e bash -l`):

```bash
export CARGO_TARGET_DIR=/tmp/ptg-novo
cd "/mnt/c/Users/mathe/Downloads/Português-pyrucr"
cargo test --workspace --no-fail-fast
cargo build --release -p terminal
cp /tmp/ptg-novo/release/ptg pacotes/npm/native/linux-x64/ptg
node pacotes/npm/testes/painel.mjs
```

Depois de mudar qualquer arquivo de `crates/terminal/src/modelos`, compile e copie o `ptg` de novo: esses arquivos ficam dentro do programa.

## 11. Next steps
1. **Next action:** instalar a extensão 0.7.0 no VS Code, se o usuário quiser, e conferir as cores em `docs/exemplos/cores.ptg`.
2. Testar o contêiner Docker, os testes automáticos no GitHub e o Rust 1.75. Nada disso foi testado.

## 12. Open questions ⚠️
- Instalar a extensão 0.7.0?

## 13. Re-attach checklist
Nothing to attach. Abra a pasta `C:\Users\mathe\Downloads\Português-pyrucr`.

---
<sub>Audit: 13/13 sections · 6 rules · 6 corrections · 8 data points · secrets removed: none found · generated by active-memory</sub>
