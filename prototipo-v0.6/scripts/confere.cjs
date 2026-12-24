const {execFileSync:run}=require('child_process'),fs=require('fs'),path=require('path'),os=require('os')
const temp=fs.mkdtempSync(path.join(os.tmpdir(),'ptg-native-'))
try{
for(const t of process.argv.slice(2)){
 const msg=run(process.execPath,[path.resolve(__dirname,'compilar.cjs'),path.resolve(__dirname,'../inteiros.ptg'),t],{cwd:temp,encoding:'utf8'})
 const cwd=msg.trim().split('Compilado em ').at(-1)
 const [exe,...args]=t==='dotnet'?['dotnet','bin/Release/net10.0/Programa.dll']:t==='java'?['java','Programa']:[path.join(cwd,process.platform==='win32'?'programa.exe':'programa')]
 const actual=run(exe,args,{cwd,encoding:'utf8',timeout:20000}).trim().split(/\s+/).map(Number)
 require('assert/strict').deepEqual(actual,[2,42,42,-5,3,2,1,1])
 console.log(t,'OK')
}
}finally{fs.rmSync(temp,{recursive:true,force:true})}
