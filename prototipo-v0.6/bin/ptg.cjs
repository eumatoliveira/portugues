#!/usr/bin/env node
'use strict'
const fs=require('node:fs'),path=require('node:path'),os=require('node:os')
const root=path.resolve(__dirname,'..'),m=require('../motor'),g=require('../projeto')
const [cmd='ajuda',arg]=process.argv.slice(2)
const read=f=>fs.readFileSync(f,'utf8')
function start(){
 const http=require('node:http')
 const files=new Set(['inicio.html','index.html','indice.js','fontes.js','ia/modelos.js','busca.js','motor.js','nativos.js'])
 for(const dir of ['documentos','docs','colab'])for(const f of fs.readdirSync(path.join(root,dir)))if(/\.(pdf|html|md|ipynb)$/i.test(f))files.add(dir+'/'+f)
 for(const f of fs.readdirSync(root))if(f.endsWith('.md'))files.add(f)
 const types={html:'text/html',js:'text/javascript',md:'text/plain',pdf:'application/pdf',ipynb:'application/octet-stream'}
 const server=http.createServer((req,res)=>{
 let name=req.url.split('?')[0].slice(1)||'inicio.html'
 if(!files.has(name)||!['HEAD','GET'].includes(req.method)||req.headers.host!=='127.0.0.1:'+server.address().port){res.writeHead(404);return res.end()}
 const f=path.join(root,name)
 if(!fs.existsSync(f)||fs.realpathSync(f)!==path.join(fs.realpathSync(root),name)){res.writeHead(404);return res.end()}
 res.writeHead(200,{'Content-Type':types[name.split('.').pop()]+'; charset=utf-8','X-Content-Type-Options':'nosniff','Cache-Control':'no-store'})
 if(req.method==='HEAD')return res.end()
 fs.createReadStream(f).on('error',()=>res.destroy()).pipe(res)
 })
 server.listen(0,'127.0.0.1',()=>console.log('Português 0.6 • http://127.0.0.1:'+server.address().port+'/  • Ctrl+C para sair'))
}
function novo(folder){
 if(!folder)throw Error('Informe um nome de pasta nova')
 const target=path.resolve(folder)
 fs.mkdirSync(target)
 for(const f of [...fs.readdirSync(root).filter(x=>x.endsWith('.md')), 'docs','documentos','colab','bin','ia','motor.js','nativos.js','inteiros.ptg','projeto.js','indice.js','fontes.js','busca.js','inicio.html','index.html','extension.js','testes.js','exemplo.ptg','english.ptg','desktop.ptg','cloud','scripts','indexar.py','verificar.py','portugol.py','INSTALAR.cmd','WSL.cmd','Dockerfile','.dockerignore','.vscode','.gitignore']){
 if(!fs.existsSync(path.join(root,f)))continue
 fs.cpSync(path.join(root,f),path.join(target,f),{recursive:true,force:false,errorOnExist:true,filter:x=>!['node_modules','.env','.venv'].includes(path.basename(x))})
 }
 if(!fs.existsSync(path.join(target,".gitignore")))fs.writeFileSync(path.join(target,".gitignore"),"node_modules/\n.env\n.venv/\ngerados/\nsite/\n")
 const pkg=JSON.parse(read(path.join(root,'package.json')))
 pkg.scripts.test='node testes.js'
 fs.writeFileSync(path.join(target,'package.json'),JSON.stringify(pkg,null,2))
 fs.copyFileSync(path.join(root,'exemplo.ptg'),path.join(target,'principal.ptg'))
 console.log(target+' • edite principal.ptg e rode npm run executar')
}
try{
 switch(cmd){
 case 'inicio':case 'docs':start();break
 case 'novo':novo(arg);break
 case 'verificar':case 'executar':{
 const p=m.compile(read(arg||'principal.ptg')),r=m.evaluate(p)
 console.log(cmd==='verificar'?'Plano válido • '+p.length+' instruções':(r.out.length?r.out:r.preview).join('\n'));break}
 case 'gerar':console.log(g.save(read(arg||'principal.ptg'),path.resolve('gerados')));break
 case 'diagnostico':{
 console.log(process.platform,os.arch(),'Node',process.version)
 const tool=process.platform==='win32'?'where.exe':'which'
 for(const n of 'npm git gh glab python python3 docker az aws gcloud java Rscript ollama'.split(' ')){
 let found=require('child_process').spawnSync(tool,[n],{encoding:'utf8'}).stdout
 console.log(n,found?.trim().split(/\r?\n/)[0]||'ausente do PATH')}
 for(const n of ['wrangler','vercel','netlify','supabase'])console.log(n,fs.existsSync(path.join(root,'cloud/node_modules/.bin',n+(process.platform==='win32'?'.cmd':'')))?'local':'opcional ausente')
 break}
 case 'ajuda':case '--help':console.log('ptg inicio | novo PASTA | executar ARQUIVO | verificar ARQUIVO | gerar ARQUIVO | diagnostico');break
 default:throw Error('Comando desconhecido. Use ptg ajuda')
 }
}catch(err){console.error('Português • '+err.message);process.exitCode=1}
