<#
.SYNOPSIS
Runs the Português compiler CLI (`ptg`) inside WSL (Linux) from Windows PowerShell.
Uses CARGO_TARGET_DIR=/tmp/ptg-wsl-target so Linux ELF artifacts do not clash with Windows `target/`.

.EXAMPLE
.\pacotes\ptg-wsl.ps1 executar docs/exemplos/ola.ptg
.\pacotes\ptg-wsl.ps1 verificar docs/exemplos/media.ptg
.\pacotes\ptg-wsl.ps1 traduzir docs/exemplos/ola.ptg --para es
#>
param(
    [Parameter(ValueFromRemainingArguments = $true)]
    [string[]]$PtgArgs
)

$ErrorActionPreference = 'Continue'
$repoRoot = Split-Path -Parent $PSScriptRoot
$drive = $repoRoot.Substring(0, 1).ToLowerInvariant()
$rest = ($repoRoot.Substring(2) -replace '\\', '/')
$wslPath = "/mnt/$drive$rest"

$escapedArgs = ($PtgArgs | ForEach-Object { "'" + ($_ -replace "'", "'\\''") + "'" }) -join ' '
$escapedPath = $wslPath -replace "'", "'\\''"
$cmd = "cd '$escapedPath' && CARGO_TARGET_DIR=/tmp/ptg-wsl-target cargo run -q -p terminal --bin ptg -- $escapedArgs"

& wsl -e bash -lc $cmd
exit $LASTEXITCODE
