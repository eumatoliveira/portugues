# Windows, WSL e Linux

## Windows 10 ou 11

Abra o terminal na raiz, após INSTALAR.cmd. Cada perfil é independente. O instalador não entra nas contas nem configura faturamento. WinGet pode exigir aceite de licença, elevação ou reinício. Se indisponível, instale o App Installer da Microsoft. Não desative políticas de execução da empresa.

    .\scripts\instalar.ps1 -Perfil dev
    .\scripts\instalar.ps1 -Perfil git
    .\scripts\instalar.ps1 -Perfil ia
    .\scripts\instalar.ps1 -Perfil docker

Dev instala Git e VS Code. Git instala gh e glab. IA instala Python 3.12, ambiente .venv, NumPy, scikit-learn, PyTorch CPU e PyMuPDF. Docker instala Docker Desktop. Azure, aws, gcp e web são os perfis de nuvem. Completo combina os perfis, pode ocupar vários GB e não instala os compiladores Linux. Se o launcher py não aparecer após a instalação, reabra o terminal e repita o perfil ia. Para saber quais comandos estão no PATH, rode npm run diagnostico.

## WSL 2 com Ubuntu 24.04

Se já houver Ubuntu com WSL 2, use a distribuição existente. Verifique no PowerShell com wsl --list --verbose. Para uma instalação nova, execute WSL.cmd como administrador ou rode o comando abaixo. Reinicie quando solicitado e crie o usuário Linux na primeira abertura.

    wsl --install -d Ubuntu-24.04

Dentro do Ubuntu, copie a pasta que extraiu em C:/PTG/Portugues para um diretório novo no seu usuário. Altere o caminho se necessário. Evite compartilhar .venv ou node_modules entre Windows e Linux. Prefira uma extração limpa.

    cp -r /mnt/c/PTG/Portugues ~/portugues-dev
    cd ~/portugues-dev
    bash scripts/linux.sh base
    source scripts/ativar.sh
    npm test
    npm start

Se a porta não abrir no Windows, confira o encaminhamento localhost do WSL ou abra inicio.html diretamente. Não exponha o servidor para a rede externa.

## Compiladores e ferramentas adicionais

    bash scripts/linux.sh nativos
    bash scripts/linux.sh dotnet
    bash scripts/linux.sh ia

O script usa apt e sudo para pacotes do sistema. Quando necessário, baixa Node 24 para ~/.local/ptg-node e verifica o SHA-256 do arquivo pelo manifesto oficial. Em cada terminal novo, use source scripts/ativar.sh. A instalação de .NET depende da distribuição disponibilizar dotnet-sdk-10.0. Confira https://learn.microsoft.com/dotnet/core/install/linux-ubuntu se necessário. Para WSL, habilite a integração do Docker Desktop com a distribuição ou use um daemon Linux, evitando conflitos.

## Remoção

A linguagem não altera automaticamente seu perfil de shell. Encerre servidores, salve seus projetos e retire o diretório da linguagem quando não precisar dele. Sistemas e ferramentas instalados via WinGet ou apt permanecem disponíveis e devem ser removidos individualmente se não forem compartilhados por outros projetos.
