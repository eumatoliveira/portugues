param([ValidateSet('dev','ia','git','docker','azure','aws','gcp','web','completo')][string]$Perfil='dev')
$ErrorActionPreference='Stop'
Set-Location (Join-Path $PSScriptRoot '..')
function Confirmar-Execucao { if ($LASTEXITCODE -ne 0) {throw "Falha com codigo $LASTEXITCODE. Veja o comando anterior."} }
function Instalar-Ferramenta ($Id,$Comando) {
 if (Get-Command $Comando -ErrorAction SilentlyContinue) {Write-Host "Encontrado $Comando";return}
 winget install --exact --id $Id --source winget
 Confirmar-Execucao
}
$perfis = if ($Perfil -eq 'completo') {@('dev','git','azure','aws','gcp','web','ia','docker')} else {@($Perfil)}
foreach ($p in $perfis) {
 switch ($p) {
 'dev' {Instalar-Ferramenta Git.Git git; Instalar-Ferramenta Microsoft.VisualStudioCode code}
 'git' {Instalar-Ferramenta GitHub.cli gh; Instalar-Ferramenta GLab.GLab glab}
 'docker' {Instalar-Ferramenta Docker.DockerDesktop docker}
 'azure' {Instalar-Ferramenta Microsoft.AzureCLI az}
 'aws' {Instalar-Ferramenta Amazon.AWSCLI aws}
 'gcp' {Instalar-Ferramenta Google.CloudSDK gcloud}
 'web' {npm.cmd install --prefix cloud --save-exact wrangler vercel netlify-cli supabase; Confirmar-Execucao}
 'ia' {
 $py = Get-Command py -ErrorAction SilentlyContinue
 $hasPython=$false
 if ($py) {py -3.12 -V; $hasPython=($LASTEXITCODE -eq 0)}
 if (!$hasPython) {
 winget install --id Python.Python.3.12 --exact --source winget
 Confirmar-Execucao
 $env:Path="$env:LOCALAPPDATA\Programs\Python\Launcher;$env:SystemRoot;$env:Path"
 }
 py -3.12 -m venv .venv
 Confirmar-Execucao
 & .\.venv\Scripts\python.exe -m pip install -r ia/requirements.txt PyMuPDF
 Confirmar-Execucao
 & .\.venv\Scripts\python.exe -m pip install torch==2.8.0 --index-url https://download.pytorch.org/whl/cpu
 Confirmar-Execucao
 }
 }
}
Write-Host 'Reabra o terminal e execute npm.cmd run diagnostico'
