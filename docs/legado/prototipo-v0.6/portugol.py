import zipfile,sys,urllib.request,json,re,hashlib,html
from pathlib import Path
base=Path(__file__).resolve().parent
rev='5640a2e95de1c5d63c11f453c324812b4d6a8f6c'
repo='UNIVALI-LITE/Portugol-Studio'
src=Path(sys.argv[1]) if len(sys.argv)>1 else base/'original.zip'
if not src.exists(): urllib.request.urlretrieve('https://codeload.github.com/'+repo+'/zip/'+rev,src)
if hashlib.sha256(src.read_bytes()).hexdigest()!='618eb2386844d4ce298f4a6e218cb862bbaf758cd8fb4cc4c752ebf89d6a16ef':raise ValueError('Arquivo diferente da revisão conferida')
z=zipfile.ZipFile(src)
rows=[]
for path in z.namelist():
 name=path.partition('/')[2]
 if name.endswith('/'):continue
 if not (name.startswith('ide/src/main/assets/ajuda/') or name.startswith('core/src/main/antlr/') and name.endswith('.g4') or re.search(r'/nucleo/bibliotecas/[^/]+[.]java$',name)):continue
 raw=z.read(path)
 title=name.split('/')[-1]
 words=[]
 if name.endswith(('.java','.html','.por','.g4')):
  t=raw.decode('utf8',errors='replace')
  if name.endswith('.html'):
   m=re.search('<title>(.*?)</title>',t,re.S|re.I)
   if m:title=html.unescape(m[1]).strip()
   t=re.sub('<(script|style).*?</\\1>',' ',t,flags=re.S)
   t=re.sub('<[^>]*>',' ',t)
  if name.endswith('.java'):t=' '.join(re.findall(r'@Documentacao\w+|public\s+\w+\s+(\w+)\(',t))
  words=sorted(set(re.findall(r'[a-záéíóúãç]{4,}',t.lower())) & set('escreva leia inteiro real cadeia vetor matriz constante função funcao enquanto para caso escolha bibliotecas soma texto logico adição atribuição repetição'.split()))
 rows.append(dict(name=name,title=title,terms=words,url='https://github.com/'+repo+'/blob/'+rev+'/'+name,sha256=hashlib.sha256(raw).hexdigest()))
(base/'fontes.js').write_text('window.fontes='+json.dumps(rows,ensure_ascii=False)+';',encoding='utf8')
from collections import Counter
print(Counter(x['name'].split('.')[-1] for x in rows))
