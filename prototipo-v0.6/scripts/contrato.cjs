const a=require('node:assert/strict'),fs=require('fs'),os=require('os'),path=require('path'),run=require('child_process').execFileSync
const temp=fs.mkdtempSync(path.join(os.tmpdir(),'ptg-test-'))
try{
const cli=path.resolve(__dirname,'../bin/ptg.cjs')
const test=(...args)=>run(process.execPath,[cli,...args],{cwd:temp,encoding:'utf8',stdio:'pipe'}).trim()
test('novo','teste')
a.throws(()=>test('novo','teste'))
a.equal(test('executar','teste/principal.ptg'),'2\n9')
for(const f of ['README.md','inicio.html','colab/Portugues.ipynb','documentos/18-pytorch.pdf','docs/01-INICIO.md'])a.ok(fs.existsSync(path.join(temp,'teste',f)),f)
a.ok(fs.existsSync(path.join(test('gerar','teste/principal.ptg'),'plano.yaml')))
console.log('Inicialização e proteção de pasta OK')
}finally{fs.rmSync(temp,{recursive:true,force:true})}
