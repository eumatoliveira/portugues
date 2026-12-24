const fs=require('fs'),path=require('path')
const src=path.resolve(__dirname,'..'),out=path.resolve('site')
fs.mkdirSync(out,{recursive:true})
for(const name of ['index.html','motor.js','nativos.js','ia/modelos.js','indice.js','fontes.js','busca.js','documentos']){
 fs.cpSync(path.join(src,name),path.join(out,name),{recursive:true})
}
console.log('Laboratório copiado para site/. Revise antes de publicar.')
