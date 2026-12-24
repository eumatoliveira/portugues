const fs=require('node:fs'),path=require('node:path'),m=require('./motor'),buscar=require('./busca')
const docs=JSON.parse(fs.readFileSync(__dirname+'/indice.js','utf8').slice(14,-1))
function build(source){
 if(/^\s*(?:language english\s+|idioma português\s+)?(?:treinar|treine|train)\s/i.test(source)){
 const p=m.compile(source),deep=p[0].motor==='PyTorch'
 return {'entrada.ptg':source,'plano.yaml':m.generate(p,'YAML'),'src/treinar.py':m.generate(p,'Python'),'requirements.txt':'scikit-learn==1.8.0\nnumpy==2.3.5\n'+(deep?'torch==2.8.0\n':''),'README.md':'# '+p[0].nome+'\n\nUse Python 3.12 em ambiente virtual. '+(deep?'Para CPU em Windows ou Linux instale primeiro python -m pip install torch==2.8.0 --index-url https://download.pytorch.org/whl/cpu . ':'')+'Rode python -m pip install -r requirements.txt e python src/treinar.py. O relatório JSON aparece no terminal. O treino não salva pesos.'}
 }
 const ui=/^(?:crie uma janela|create a window) (.{1,70})$/im.exec(source)
 let body=ui?source.replace(ui[0],''):source
 const plan=m.compile(body)
 if(!plan.length&&!ui)throw Error('Digite uma instrução')
 let files={},res=m.evaluate(plan)
 const js=m.generate(plan,'JavaScript')
 files['src/logica/programa.cjs']='function executar(){\n'+js.split('\n').map(l=>'  '+l).join('\n')+'\n  return resultado;\n}\nmodule.exports={executar};\nif(require.main===module) executar();\n'
 for(let [lang,name] of Object.entries({Python:'backend.py',TypeScript:'backend.ts','C++':'backend.cpp',R:'backend.R',Java:'Programa.java'}))files['destinos/'+name]=m.generate(plan,lang)
 if(plan.length&&plan.every(x=>['numero','resultado','contar','mais','menos','vezes'].includes(x.op))){
 for(const [lang,name] of Object.entries({C:'programa.c','C#':'Program.cs',Fortran:'programa.f90',COBOL:'programa.cob',Assembly:'programa.s'}))files['destinos/'+name]=m.generate(plan,lang)
 files['destinos/Programa.csproj']='<Project Sdk="Microsoft.NET.Sdk"><PropertyGroup><OutputType>Exe</OutputType><TargetFramework>net10.0</TargetFramework></PropertyGroup></Project>'
 }else files['destinos/LIMITES.md']='Os cinco destinos inteiros aceitam soma, subtração, multiplicação, contagem e repetição. Veja inteiros.ptg.'
 files['plano.yaml']=m.generate(plan,'YAML')
 files['entrada.ptg']=source
 files['testes/programa.test.cjs']="const assert=require('node:assert/strict');\nconst {executar}=require('../src/logica/programa.cjs');\nassert.equal(executar(),"+JSON.stringify(res.preview.at(-1)??null)+");\n"
 files['Dockerfile']='FROM node:22-alpine\nWORKDIR /app\nCOPY src/ ./src/\nUSER node\nCMD ["node","src/logica/programa.cjs"]\n'
 files['.dockerignore']='*\n!src/\n!src/**\n'
 files['docs/arquitetura.md']='# Projeto gerado\n\nEdite o .ptg original. Os demais arquivos podem ser regenerados. Execute node testes/programa.test.cjs para comparar o resultado final com a prévia.\n\nO Dockerfile executa apenas a lógica Node. Os outros destinos são alternativas independentes.\n\n## Guias por instrução\n'+source.split('\n').map((l,i)=>'Linha '+(i+1)+' — '+(buscar(docs,m.normalize(l))[0]?.file||'sem referência')).join('\n\n')
 if(ui){
 const esc=s=>String(s).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;')
 files['desktop/main.cjs']=`const {app,BrowserWindow}=require('electron')
app.whenReady().then(()=>{
 const win=new BrowserWindow({width:720,height:480,webPreferences:{sandbox:true,nodeIntegration:false,contextIsolation:true}})
 win.webContents.setWindowOpenHandler(()=>({action:'deny'}))
 win.webContents.on('will-navigate',e=>e.preventDefault())
 win.loadFile(require('path').join(__dirname,'index.html'))
})
app.on('window-all-closed',()=>app.quit())`
 files['desktop/index.html']=`<!doctype html><meta charset="utf-8"><meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'self'"><link rel="stylesheet" href="estilo.css"><title>${esc(ui[1])}</title><main><h1>${esc(ui[1])}</h1><pre>${esc(res.out.join('\n'))}</pre></main>`
 files['desktop/estilo.css']='body{background:#eff5ee;color:#163933;font:18px system-ui;padding:6vw}main{background:white;border-radius:18px;padding:32px}pre{font-size:24px;white-space:pre-wrap}'
 files['desktop/package.json']=JSON.stringify({name:'desktop-ptg',version:'0.1.0',private:true,main:'main.cjs',scripts:{start:'electron .'}},null,2)
 }
 return files
}
function save(source,parent){
 const files=build(source)
 fs.mkdirSync(parent,{recursive:true})
 const base=fs.mkdtempSync(path.join(parent,'ptg-'))
 for(let [name,t] of Object.entries(files)){
 let p=path.join(base,name);fs.mkdirSync(path.dirname(p),{recursive:true});fs.writeFileSync(p,t,{flag:'wx'})
 }
 return base
}
module.exports={build,save}
if(require.main===module)console.log(save(fs.readFileSync(process.argv[2]||'exemplo.ptg','utf8'),path.resolve('gerados')))
