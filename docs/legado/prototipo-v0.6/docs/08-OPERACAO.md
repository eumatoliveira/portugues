# Diagnóstico e recuperação

## Antes de abrir um incidente

Rode npm run diagnostico e npm test. Guarde o sistema operacional, a versão do Node, um .ptg com dados fictícios e o erro completo sem caminhos pessoais nem credenciais. O diagnóstico verifica o PATH e alguns executáveis locais, sem conferir permissões de contas.

## Falhas frequentes

- npm não encontrado. Feche e abra o terminal. Confira node --version e npm.cmd --version. No Linux, carregue source scripts/ativar.sh.
- A pasta já existe. Troque o nome usado com npm run novo. O programa evita sobrescrever arquivos existentes.
- O navegador não abriu. Copie o endereço completo mostrado pelo terminal ou abra inicio.html após extrair o ZIP. Não abra arquivos dentro da visualização compactada.
- A prévia funciona e o binário não imprime. Use imprimir ou print explicitamente. O valor calculado é diferente de uma instrução de saída.
- Um compilador está ausente. Confira gcc --version, g++ --version, gfortran --version, cobc -V, java -version ou dotnet --list-sdks, conforme o alvo.
- Porta Docker ocupada. Confira docker ps. Altere somente a porta do host, mantendo o endereço 127.0.0.1. Pare os serviços com npm run servicos -- parar.
- IA muito lenta. Use um exemplo linear antes de tentar a CNN. Confirme o Python da .venv e o espaço em disco. Não armazene chaves no notebook.

## Testes e reversão

Crie uma ramificação Git por mudança. Registre um caso mínimo que falha. Corrija a regra de origem, rode npm test, confira os destinos afetados e gere uma nova cópia. Reverter uma mudança de linguagem requer restaurar a versão anterior do motor e regenerar. Não altere bancos ou arquivos de usuários como parte desse procedimento.

SHA256SUMS.txt registra os arquivos da entrega, exceto o próprio manifesto. No Linux, na raiz original, use sha256sum -c SHA256SUMS.txt. Mudanças locais invalidam os hashes. O manifesto detecta corrupção acidental e não é uma assinatura digital.
