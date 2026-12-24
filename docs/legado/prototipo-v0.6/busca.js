function buscar(docs,q){
 const limpa=s=>s.normalize('NFD').replace(/[\u0300-\u036f]/g,'').toLowerCase().replace(/(\d)\s*\+/g,'$1 mais ')
 let words=limpa(q).split(/[^a-z]+/).filter(w=>w.length>2)
 return docs.map(d=>{
 let t=limpa(d.text), score=words.reduce((n,w)=>n+(t.includes(w)?1:0),0)
 if(/repita|conte de/.test(q.toLowerCase())&&d.file.startsWith('02-'))score+=6
 if(/\d\s*(vezes|mais|menos|\+)/i.test(q)&&d.file.startsWith('01-'))score+=4
 if(/m[eé]dia/i.test(q)&&d.file.startsWith('04-'))score+=6
 if(/treinar|treine|train /i.test(q)&&d.file.startsWith(/neural|conv|pytorch/i.test(q)?'18-':'17-'))score+=20
 return {...d,score}
 }).filter(x=>x.score).sort((a,b)=>b.score-a.score)
}
if(typeof module!=='undefined')module.exports=buscar
