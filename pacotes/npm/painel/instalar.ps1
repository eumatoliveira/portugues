<#
Instala os programas usados pela linguagem Português.
Aberto pelo painel, como administrador. Pergunta antes de cada instalação.
Use -Simular para ver os comandos sem instalar nada.
#>
param([string]$Itens = '', [switch]$Simular)

[Console]::OutputEncoding = [Text.Encoding]::UTF8
$programas = [ordered]@{
    node   = @{ Nome = 'Node.js';        Comando = 'winget'; Args = @('install', '--exact', '--id', 'OpenJS.NodeJS.LTS', '--source', 'winget') }
    wsl    = @{ Nome = 'Ubuntu no WSL';  Comando = 'wsl';    Args = @('--install', '-d', 'Ubuntu') }
    docker = @{ Nome = 'Docker Desktop'; Comando = 'winget'; Args = @('install', '--exact', '--id', 'Docker.DockerDesktop', '--source', 'winget') }
    vscode = @{ Nome = 'VS Code';        Comando = 'winget'; Args = @('install', '--exact', '--id', 'Microsoft.VisualStudioCode', '--source', 'winget') }
}

Write-Host "`nInstalar programas da linguagem Português`n" -ForegroundColor Cyan
$falhas = 0
foreach ($id in $Itens.Split(',')) {
    $p = $programas[$id]
    if (-not $p) { continue }
    Write-Host "$($p.Nome)" -ForegroundColor Yellow
    Write-Host "  Comando: $($p.Comando) $($p.Args -join ' ')"
    if ($Simular) { continue }
    if ((Read-Host '  Instalar agora? Digite S para sim ou N para pular') -notmatch '^[sS]') {
        Write-Host "  Pulado.`n"
        continue
    }
    & $p.Comando @($p.Args)
    if ($LASTEXITCODE -eq 0) { Write-Host "  Pronto.`n" -ForegroundColor Green }
    else { $falhas++; Write-Host "  Não terminou. Código: $LASTEXITCODE`n" -ForegroundColor Red }
}
if ($Simular) { exit 0 }
Write-Host 'Fim. Feche e abra o painel de novo para ele encontrar os programas.' -ForegroundColor Cyan
if ($Itens -match 'wsl|docker') { Write-Host 'O Ubuntu e o Docker podem pedir para reiniciar o computador.' }
Read-Host 'Aperte Enter para fechar'
exit $falhas
