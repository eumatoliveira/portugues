# Evidências da versão 0.6

## Verificações locais

Ambiente de referência Linux x86-64, Node 24 e Python 3.12. Os exemplos são didáticos. A saída esperada de inteiros.ptg foi comparada numericamente em C, C++, Java, C# com .NET 10, Fortran, COBOL e Assembly. Os sete produziram 2, 42, 42, -5, 3, 2, 1, 1. A instalação temporária do GnuCOBOL avisou sobre versões diferentes da libxml durante o teste. Nenhuma biblioteca do ambiente foi empacotada.

O teste em Chromium verificou a entrada de uma soma, os sete geradores, um download C++ e a geração da rede convolucional. A validação do VS Code usa uma simulação da API. O notebook foi validado como arquivo e suas células Python foram executadas sequencialmente em ambiente local. A CNN obteve 97,5% no exemplo de dígitos. A execução do kernel Jupyter via cliente não foi concluída no ambiente de teste.

## Verificações ainda necessárias

Teste em Windows e WSL reais, integração do editor VS Code instalado, Ollama, R, verificação estática de TypeScript, Google Colab hospedado, Docker e serviços, Electron, CI remota e contas cloud. Os instaladores foram preparados sem executar instalações administrativas no seu computador. Os comandos de nuvem não foram executados. Revise o conteúdo dos scripts antes de usá-los.

Não há suporte irrestrito a frases livres. A seleção de modelos, operadores e destinos segue o vocabulário documentado. A instalação básica não exige IA. O pacote não inclui binários de terceiros necessários para executar SDKs ou modelos.
