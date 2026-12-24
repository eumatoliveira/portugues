from pathlib import Path
import os,subprocess,tempfile,shutil
root=Path(__file__).parent.resolve()
with tempfile.TemporaryDirectory() as temp:
 def run(*args):
  return subprocess.check_output(args,cwd=temp,text=True).strip()
 print(run('node',str(root/'testes.js')))
 p=Path(run('node',str(root/'projeto.js'),str(root/'exemplo.ptg')))
 for cmd in [('node','testes/programa.test.cjs'),('node','src/logica/programa.cjs'),('node','destinos/backend.ts'),('java','destinos/Programa.java'),('python','destinos/backend.py'),('Rscript','destinos/backend.R'),('g++','destinos/backend.cpp')]:
  if not shutil.which(cmd[0]):print('AUSENTE',cmd[0]);continue
  if cmd[0]=='g++':
   exe=str(p/('run.exe' if os.name=='nt' else 'run'))
   run('g++','-std=c++17',str(p/cmd[1]),'-o',exe)
   out=run(exe)
  else:out=run(cmd[0],str(p/cmd[1]))
  assert list(map(float,out.split()))==[2,9],out
  print('OK',cmd)
