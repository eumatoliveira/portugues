const fs=require('fs'),crypto=require('crypto'),path=require('path')
const dir=path.join(__dirname,'../cloud'),file=path.join(dir,'.env')
const [cmd='status',svc]=process.argv.slice(2)
const actions={iniciar:['up','-d'],parar:['down'],status:['ps'],validar:['config','--quiet']}
if(!Object.hasOwn(actions,cmd)||svc&&(!['neo4j','postgres','redis'].includes(svc)||cmd!=='iniciar'))throw Error('Use iniciar [neo4j|postgres|redis], validar, status ou parar')
if(!fs.existsSync(file))fs.writeFileSync(file,['NEO4J','PG','REDIS'].map(k=>'PTG_'+k+'='+crypto.randomBytes(24).toString('hex')).join('\n')+'\n',{flag:'wx',mode:0o600})
const r=require('child_process').spawnSync('docker',['compose','--env-file','.env','-f','compose.yaml',...actions[cmd],...(svc?[svc]:[])],{cwd:dir,stdio:'inherit'})
if(r.error)console.error('Verifique Docker Compose e o daemon.',r.error.message)
process.exitCode=r.status??1
