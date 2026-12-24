@echo off
setlocal
cd /d "%~dp0"
where node >nul 2>&1 || goto node
node -e "process.exit(Number(process.versions.node.split('.')[0])<22?1:0)" || goto node
where npm.cmd >nul 2>&1 || goto node
goto ready
:node
where winget >nul 2>&1 || goto manual
winget install --id OpenJS.NodeJS.LTS --exact --source winget
set "PATH=%ProgramFiles%\nodejs;%PATH%"
node -e "process.exit(Number(process.versions.node.split('.')[0])<22?1:0)" || goto manual
where npm.cmd >nul 2>&1 || goto manual
:ready
call npm.cmd install --offline --ignore-scripts --no-audit --no-fund || goto fail
call npm.cmd test || goto fail
start "" "%~dp0inicio.html"
echo Pronto. Para iniciar o servidor use npm.cmd start
pause
exit /b 0
:manual
echo Instale Node LTS com npm em https://nodejs.org/en/download e reabra este arquivo.
:fail
pause
exit /b 1
