import nbformat as n, pathlib,json,tempfile,os
r=pathlib.Path(__file__).resolve().parent.parent
nb=n.v4.new_notebook(metadata={'kernelspec':{'name':'python3','display_name':'Python 3','language':'python'}})
def md(s):nb.cells.append(n.v4.new_markdown_cell(s))
def code(s):nb.cells.append(n.v4.new_code_cell(s))
md('# Português 0.6 · laboratório Colab\nExecute de cima para baixo em uma sessão Python com CPU. Não envie credenciais. O notebook traz uma cópia do motor. A instalação via pip só ocorre se algum módulo estiver ausente. A sessão é temporária.')
code("""import sys, os, shutil, tempfile, subprocess, importlib.util
from pathlib import Path
pasta=Path(tempfile.mkdtemp(prefix='ptg-'))
for pacote,modulo in [('numpy','numpy'),('scikit-learn','sklearn'),('torch','torch')]:
    if importlib.util.find_spec(modulo) is None:
        subprocess.check_call([sys.executable,'-m','pip','install',pacote])
if not shutil.which('node'):
    subprocess.check_call([sys.executable,'-m','pip','install','nodejs-wheel'])
print(pasta)""")
md('## Motor incluído\nEsta célula cria os quatro arquivos necessários para traduzir frases. Para atualizar o motor, use as versões correspondentes do ZIP.')
code('arquivos='+repr({k:(r/k).read_text() for k in ['motor.js','nativos.js','ia/modelos.js','bin/ptg.cjs'] if k!='bin/ptg.cjs'})+'''
for nome,conteudo in arquivos.items():
    arquivo=pasta/nome
    arquivo.parent.mkdir(exist_ok=True,parents=True)
    arquivo.write_text(conteudo,encoding="utf8")
def traduzir(frase):
    js="const m=require('./motor');process.stdout.write(m.generate(m.compile(require('fs').readFileSync(0,'utf8')),'Python'))"
    return subprocess.run(['node','-e',js],input=frase,text=True,cwd=pasta,capture_output=True,check=True).stdout''')
md('## Traduza e confira\nAltere a frase em português ou inglês. Exemplos válidos incluem “treinar rede neural”, “train random forest” e “imprimir 2 mais 3”.')
code("""frase='treinar rede convolucional'
programa=pasta/'treinar.py'
programa.write_text(traduzir(frase),encoding='utf8')
print(programa.read_text())""")
md('## Execute após revisar o Python acima\nO modelo usa CPU e dados locais. A sessão não salva pesos.')
code("print(subprocess.check_output([sys.executable,str(programa)],cwd=pasta,text=True,timeout=180))")
code("""if 'google.colab' in sys.modules:
    from google.colab import files
    files.download(str(programa))""")
n.validate(nb);n.write(nb,r/'colab/Portugues.ipynb')
