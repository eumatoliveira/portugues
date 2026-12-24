from pathlib import Path
import json,sys,subprocess,tempfile,math,platform
root=Path(__file__).resolve().parent.parent
result=[]
with tempfile.TemporaryDirectory() as tmp:
 for sample in sorted((root/'ia/exemplos').glob('*.ptg')):
  folder=Path(subprocess.check_output(['node',root/'projeto.js',sample],cwd=tmp,text=True).strip())
  p=folder/'src/treinar.py'
  assert p.read_text(encoding='utf8')==sample.with_suffix('.py').read_text(encoding='utf8')
  data=json.loads(subprocess.check_output([sys.executable,p],text=True,timeout=120))
  assert data['modelo']==sample.stem and data['teste']>0
  for key in {'acuracia','f1_macro','silhueta','mae','r2'} & data.keys():assert math.isfinite(data[key])
  result.append(data)
  print(data, file=sys.stderr)
assert len(result)==9
print(json.dumps(result,indent=2))
