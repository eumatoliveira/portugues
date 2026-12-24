#!/bin/sh
cd "$(dirname "$0")/.." || exit 1
if ! command -v ptg >/dev/null 2>&1; then
  echo "O comando ptg não foi encontrado."
  echo "Veja no README da linguagem como instalar."
  printf "Aperte Enter para fechar. "
  read -r _
  exit 1
fi
exec ptg painel
