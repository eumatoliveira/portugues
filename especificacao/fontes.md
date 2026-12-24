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
| LLVM NVPTX gera PTX (`nvptx64-nvidia-cuda`, `ptx_kernel`) — roadmap v2.x | https://llvm.org/docs/NVPTXUsage.html | ✅ verificado |
| CUDA kernel declarado com `__global__` — roadmap v2.x | https://docs.nvidia.com/cuda/cuda-programming-guide/02-basics/intro-to-cuda-cpp.html | ✅ verificado |
| `rustup` como referência de gerenciador de toolchains — roadmap v0.7 | https://rust-lang.github.io/rustup/ | ✅ verificado |
| Rust Reference: identificadores normalizados em NFC | https://doc.rust-lang.org/reference/identifiers.html | ⚠️ reverificar (relatado sem confirmação de origem pelo host) |
| Descida recursiva e Pratt parsing | https://craftinginterpreters.com/ | ⚠️ reverificar (idem) |
| Interface `Diagnostic` e `DiagnosticSeverity` 1–4 (LSP 3.17) | https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/ | ⚠️ reverificar (idem) |
| IBM z/OS Connect expõe apps z/OS como APIs REST — roadmap v3.x | https://www.ibm.com/products/zos-connect | ⚠️ reverificar (idem) |
| GnuCOBOL traduz COBOL → C — roadmap v3.x | https://gnucobol.sourceforge.io/ | ❌ NÃO CONFIRMADO (bloqueado por verificação anti-bot; não contornado) |
| VRAM/RAM e fluidez de `qwen2.5-coder:0.5b` em GPU modesta — roadmap v0.6 | `prototipo-v0.5/FONTES.md` | ❌ NÃO CONFIRMADO (medir no hardware real antes de afirmar) |
