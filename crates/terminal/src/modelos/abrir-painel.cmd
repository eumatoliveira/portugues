@echo off
title Painel da linguagem Portugues
where ptg >nul 2>nul
if errorlevel 1 (
  echo O comando ptg nao foi encontrado.
  echo Veja no README da linguagem como instalar.
  pause
  exit /b 1
)
cd /d "%~dp0.."
call ptg painel
if errorlevel 1 pause
