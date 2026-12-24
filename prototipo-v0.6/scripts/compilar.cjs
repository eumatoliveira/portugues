const fs=require('fs'),path=require('path'),run=require('child_process').execFileSync
const [arq='principal.ptg',alvo='c']=process.argv.slice(2)
const linux=process.platform==='linux'
const bin=process.platform==='win32'?'programa.exe':'programa'
const cmds={c:['gcc','-std=c17','programa.c','-o',bin],cpp:['g++','-std=c++17','backend.cpp','-o',bin],fortran:['gfortran','programa.f90','-o',bin],cobol:['cobc','-free','-x','programa.cob','-o',bin],asm:['gcc','programa.s','-o',bin],java:['javac','-encoding','UTF-8','Programa.java'],dotnet:['dotnet','build','Programa.csproj','-c','Release']}
try{
 if(!Object.hasOwn(cmds,alvo))throw Error('Use '+Object.keys(cmds).join(', '))
 if(alvo==='asm'&&(!linux||process.arch!=='x64'))throw Error('Use Linux ou WSL x86-64')
 const source=fs.readFileSync(arq,'utf8')
 const dir=path.join(require('../projeto').save(source,path.resolve('gerados')),'destinos')
 const [tool,...args]=cmds[alvo]
 if(!fs.existsSync(path.join(dir,args.find(x=>/\.(c|cpp|s|f90|cob|java|csproj)$/.test(x)))))throw Error('Destino indisponível para estas instruções. Consulte docs/04-NATIVOS.md')
 try{run(tool,args,{cwd:dir,stdio:'inherit',timeout:180000})}catch(err){if(alvo!=='java'||err.code!=='ENOENT')throw err;run('java',['-m','jdk.compiler/com.sun.tools.javac.Main',...args],{cwd:dir,stdio:'inherit',timeout:180000})}
 console.log('Compilado em '+dir)
}catch(e){console.error(e.message);process.exitCode=1}
