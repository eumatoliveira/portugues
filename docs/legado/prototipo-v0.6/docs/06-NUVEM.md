# Git, CI e publicação opcional

## Controle de versão

O ZIP inclui .gitignore, um fluxo GitHub Actions e um arquivo GitLab CI para testes e build. Em um diretório novo use git init, git status e git add com caminhos explícitos. Confira git diff --cached antes de criar o commit. Mantenha fora do repositório senhas, tokens, diretórios gerados e dados reais. Os fluxos não publicam o site. Configure permissões e minutos de CI antes do primeiro push.

Para autenticar no seu computador, use gh auth login para GitHub ou glab auth login para GitLab. Confirme com gh auth status ou glab auth status. São alternativas. Os comandos de login são manuais.

## Gere um artefato estático

Rode npm run build na raiz. Confira os arquivos de site antes de compartilhar. O build copia o editor, o motor e os PDFs para essa pasta. Quaisquer arquivos antigos dela permanecem. Comece com uma pasta limpa e use documentos públicos. A distribuição não executa compiladores nativos nem treina modelos no servidor.

## Contêiner local

    docker build -t portugues-lab:0.6 .
    docker run --rm -p 127.0.0.1:8080:8080 portugues-lab:0.6

Acesse http://127.0.0.1:8080. O Dockerfile da raiz serve o editor. Já o Dockerfile de um projeto gerado executa o programa Node.

## Ferramentas por provedor

Os perfis do Windows são chamados com .\scripts\instalar.ps1 -Perfil seguido do nome. Instale um por vez. A versão das ferramentas web é resolvida no momento da instalação e gravada em cloud/package-lock.json. Revise o lockfile antes de reutilizá-lo.

- azure instala Azure CLI. Use az version e, depois de autenticar, az account show. Em Azure Static Web Apps indique a raiz do repositório, comando npm run build e pasta de saída site.
- aws instala AWS CLI. Verifique aws --version. Para AWS Amplify Hosting use npm ci e npm run build com baseDirectory site e padrão **/*. Evite expor um bucket S3 diretamente.
- gcp instala Google Cloud CLI. Confira gcloud version e gcloud config list. Para Cloud Run construa a imagem do Dockerfile da raiz e configure porta 8080. Revise identidade e acesso antes de publicar.
- web instala Wrangler, Vercel CLI, Netlify CLI e Supabase CLI no diretório cloud. No Linux execute npm install --prefix cloud --save-exact wrangler vercel netlify-cli supabase. Use Node 24 para este perfil.
- Cloudflare Pages pode usar npm run build e site como saída. Teste localmente com npm --prefix cloud run cloudflare -- pages dev ../site.
- Vercel e Netlify podem usar a raiz, npm run build e site como diretório publicado. Confira as CLIs locais com npm --prefix cloud run vercel -- --version e npm --prefix cloud run netlify -- --version.
- Supabase é separado da hospedagem estática. Consulte o guia de dados.

## Revisão antes de publicar

Escolha somente um destino. Revise licença dos PDFs, domínio, acesso, retenção, limites e orçamento. Teste uma prévia protegida. Guarde o artefato anterior com a revisão Git. Se a publicação falhar, restaure a revisão anterior no provedor e valide novamente o editor. Não há provisionamento, autenticação ou deploy automático.

## Referências

https://learn.microsoft.com/cli/azure/install-azure-cli-windows

https://docs.aws.amazon.com/cli/latest/userguide/getting-started-install.html

https://cloud.google.com/sdk/docs/install

https://developers.cloudflare.com/workers/wrangler/install-and-update/

https://vercel.com/docs/cli

https://docs.netlify.com/api-and-cli-guides/cli-guides/get-started-with-cli/

https://supabase.com/docs/guides/local-development/cli/getting-started
