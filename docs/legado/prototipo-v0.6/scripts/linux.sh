#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
perfil=${1:-base}
case "$perfil" in base|nativos|ia|dotnet) ;; *) echo 'Use base, ia, nativos ou dotnet'; exit 2;; esac
if ! command -v apt-get >/dev/null; then echo 'Use Ubuntu ou Debian com apt'; exit 1; fi
sudo apt-get update
sudo apt-get install -y ca-certificates curl xz-utils git
if ! command -v npm >/dev/null || ! node -e 'process.exit(Number(process.versions.node.split(".")[0])<22?1:0)' 2>/dev/null; then
 case "$(uname -m)" in x86_64) a=x64;; aarch64) a=arm64;; *) echo 'Arquitetura sem pacote automático'; exit 1;; esac
 tmp=$(mktemp -d)
 u=https://nodejs.org/dist/latest-v24.x
 curl -fsSL "$u/SHASUMS256.txt" -o "$tmp/somas"
 file=$(awk -v arch="linux-$a.tar.xz" 'index($2,arch) {print $2;exit}' "$tmp/somas")
 [[ "$file" =~ ^node-v24\.[0-9]+\.[0-9]+-linux-(x64|arm64)\.tar\.xz$ ]]
 curl -fsSL "$u/$file" -o "$tmp/$file"
 (cd "$tmp"; grep -F "  $file" somas | sha256sum -c -)
 mkdir -p "$HOME/.local/ptg-node"
 tar -xJf "$tmp/$file" --strip-components=1 -C "$HOME/.local/ptg-node"
 export PATH="$HOME/.local/ptg-node/bin:$PATH"
 echo 'Em novos terminais use source scripts/ativar.sh'
fi
npm install --offline --ignore-scripts --no-audit --no-fund
npm test
case "$perfil" in
 nativos) sudo apt-get install -y build-essential binutils gfortran gnucobol default-jdk r-base-core;;
 dotnet) sudo apt-get install -y dotnet-sdk-10.0;;
 ia) sudo apt-get install -y python3-venv; python3 -m venv .venv
 .venv/bin/python -m pip install -r ia/requirements.txt PyMuPDF
 .venv/bin/python -m pip install torch==2.8.0 --index-url https://download.pytorch.org/whl/cpu;;
esac
