"""Execute na pasta do projeto com Python 3 e PyMuPDF instalado."""
from pathlib import Path
import json,hashlib,fitz
root=Path(__file__).resolve().parent
docs=[]
for p in sorted((root/'documentos').glob('*.pdf')):
    digest=hashlib.sha256(p.read_bytes()).hexdigest()
    with fitz.open(p) as pdf:
        for page in pdf:
            t=page.get_text().strip()
            if not t: print('Sem texto',p.name,page.number+1)
            else: docs.append(dict(file=p.name,page=page.number+1,text=t,hash=digest))
(root/'indice.js').write_text('window.acervo='+json.dumps(docs,ensure_ascii=False)+';',encoding='utf8')
print(len(docs),'páginas indexadas')
