const nativoLocal=typeof module==='undefined'?nativo:require('./nativos')
const iaLocal=typeof module==='undefined'?{identificarIA,pythonIA}:require('./ia/modelos')
function normalize(s){
 s=s.replace(/^repeat (\d+) times?\b/i,'repita $1 vezes').replace(/^print /i,'imprimir ').replace(/^escreva /i,'imprimir ')
 return s.replace(/^(repita \d+ vezes )?(.*)$/i,(_,r='',v)=>{
 v=v.replace(/^print /i,'imprimir ').replace(/^imprimir text /i,'imprimir texto ')
 if(/^imprimir texto /i.test(v))return r+v
 if(!/^(imprimir )?(\d|average of |mean of |result$|count from )/i.test(v))return r+v
 return r+v.replace(/\b(plus|minus|times|divided by|equals|result|count from|to|average of|mean of|and)\b/gi,w=>({'plus':'mais','minus':'menos','times':'vezes','divided by':'dividido por','equals':'igual','result':'resultado','count from':'conte de','to':'até','average of':'média de','mean of':'média de','and':'e'})[w.toLowerCase()])
 })
}
function compile(source){
 const ai=iaLocal.identificarIA(source); if(ai)return [ai]
 if(source.length>5000)throw Error('Limite de 5000 caracteres')
 const steps=[]
 let total=0
 for(let [i,line] of source.split('\n').entries()){
 let s=line.trim().replace(/\s+/g,' ')
 if(!s||/^(idioma português|language english)$/i.test(s))continue
 s=normalize(s)
 function fail(msg){throw Error('Linha '+(i+1)+' • '+msg)}
 let n=1
 const r=s.match(/^repita (\d{1,4}) vez(?:es)?(?: (.+))?$/i)
 if(r){
 n=Number(r[1])
 if(!n||n>1000)fail('Use de 1 a 1000 repetições')
 if(!r[2]){
 let last=steps.at(-1)
 if(!last||last.n!==1||last.op==='contar')fail('Escreva uma conta ou impressão antes de repetir')
 total+=n-1
 if(total>1000)fail('Limite de 1000 resultados')
 last.n=n
 continue
 }
 s=r[2]
 }
 let print=/^imprimir /i.test(s)
 if(print)s=s.slice(9)
 if(!/^texto /i.test(s))s=s.replace(/^(\d+)\s*\+\s*(\d+)/,'$1 mais $2')
 let t=s.toLowerCase().replace(/ *(?:igual|=)$/,'').trim()
 let m=t.match(/^(\d{1,6})(?: (mais|menos|vezes|dividido por)(?: e)? (\d{1,6}))?$/)
 let c=t.match(/^conte de (\d{1,6}) at[eé] (\d{1,6})$/)
 let step={n,print}
 if(print&&/^texto /i.test(s))Object.assign(step,{op:'texto',value:s.slice(6)})
 else if(/^m[eé]dia de \d{1,6}(?: (?:e )?\d{1,6})+$/.test(t))Object.assign(step,{op:'media',values:t.match(/\d+/g).map(Number)})
 else if(m){
 let a=+m[1],b=Number(m[3]||0),op=m[2]||'numero'
 if(op==='dividido por'&&!b)fail('Divisão por zero')
 Object.assign(step,{op,a,b})
 }else if(c&&n===1){
 let a=+c[1],b=+c[2],d=a<=b?1:-1
 Object.assign(step,{op:'contar',a,d,n:Math.abs(a-b)+1})
 }else if(t==='resultado'&&steps.length)step.op='resultado'
 else if(print&&!/^(?:\d|resultado$)/i.test(s))Object.assign(step,{op:'texto',value:s})
 else fail('Complete a instrução. Exemplo: 1 mais 1 ou imprimir olá')
 total+=step.n
 if(total>1000)fail('Limite de 1000 resultados')
 steps.push(step)
 }
 return steps
}
function evaluate(steps){
 if(steps[0]?.op==='treinar')return {preview:[steps[0].nome+' • '+steps[0].motor],out:['Execute o Python gerado para treinar em CPU.']}
 let v,preview=[],out=[]
 for(let x of steps)for(let i=0;i<x.n;i++){
 const {a,b,op}=x
 switch(op){
 case 'media':v=x.values.reduce((a,b)=>a+b,0)/x.values.length;break
 case 'mais':v=a+b;break
 case 'menos':v=a-b;break
 case 'vezes':v=a*b;break
 case 'dividido por':v=a/b;break
 case 'numero':v=a;break
 case 'contar':v=a+i*x.d;break
 case 'texto':v=x.value;break
 }
 preview.push(v)
 if(x.print)out.push(v)
 }
 return {preview,out}
}
function generate(steps,lang){
 if(['C','C#','COBOL','Fortran','Assembly'].includes(lang))return nativoLocal(steps,lang)
 if(steps[0]?.op==='treinar'&&lang!=='YAML'){
 if(lang!=='Python')throw Error('Para treino selecione Python ou YAML')
 return iaLocal.pythonIA(steps[0])
 }
 if(lang==='Java'){
 let lines=['class Programa {',' public static void main(String[] args) {','  Object resultado = null;']
 for(let x of steps){
 let {a,b,n,op}=x
 let sign={mais:'+',menos:'-',vezes:'*','dividido por':'/'}[op]
 let expr=sign?a+'.0 '+sign+' '+b:op==='texto'?JSON.stringify(x.value):op==='resultado'?'resultado':op==='contar'?a+'.0 + i * '+x.d:op==='media'?'('+x.values.join(' + ')+') / '+x.values.length+'.0':a+'.0'
 lines.push('  for(int i=0;i<'+n+';i++){','   resultado = '+expr+';')
 if(x.print)lines.push('   System.out.println(resultado);')
 lines.push('  }')
 }
 return lines.concat(' }','}').join('\n')
 }
 if(lang==='YAML')return steps.map(x=>'- '+JSON.stringify(x)).join('\n')||'[]'
 if(lang==='R'||lang==='C++'){
 let cpp=lang==='C++'
 let lines=cpp?['#include <iostream>','#include <variant>','#include <string>','int main(){','  std::variant<double,std::string> resultado = 0.0;']:['resultado <- NULL']
 for(let x of steps){
 let {a,b,n,op}=x
 let sign={mais:'+',menos:'-',vezes:'*','dividido por':'/'}[op]
 let expr=sign?a+'.0 '+sign+' '+b:op==='texto'?JSON.stringify(x.value):op==='resultado'?'resultado':op==='contar'?a+'.0 + i * '+x.d:op==='media'?(cpp?'('+x.values.join(' + ')+') / '+x.values.length+'.0':'mean(c('+x.values.join(', ')+'))'):a+'.0'
 if(cpp&&op==='texto')expr='std::string('+expr+')'
 lines.push(cpp?'  for(int i=0;i<'+n+';++i){':'for(i in 0:'+ (n-1)+'){')
 lines.push(cpp?'    resultado = '+expr+';':'  resultado <- '+expr)
 if(x.print)lines.push(cpp?'    std::visit([](const auto& v){std::cout << v << std::endl;}, resultado);':'  cat(resultado, "\\n", sep="")')
 lines.push('}')
 }
 if(cpp)lines.push('}')
 return lines.join('\n')
 }
 let py=lang==='Python',lines=[py?'resultado = None':lang==='TypeScript'?'let resultado: number | string | null = null;':'let resultado = null;']
 for(let x of steps){
 let {a,b,op,n}=x
 let symbol={mais:'+',menos:'-',vezes:'*','dividido por':'/'}[op]
 let expr=symbol?a+' '+symbol+' '+b:op==='texto'?JSON.stringify(x.value):op==='resultado'?'resultado':op==='contar'?a+' + i * '+x.d:String(a)
 if(op==='media')expr='('+x.values.join(' + ')+') / '+x.values.length
 let loop=n>1||op==='contar',pad=loop?'    ':''
 if(loop)lines.push(py?'for i in range('+n+'):':'for (let i = 0; i < '+n+'; i++) {')
 lines.push(pad+'resultado = '+expr+(py?'':';'))
 if(x.print)lines.push(pad+(py?'print(resultado)':'console.log(resultado);'))
 if(loop&&!py)lines.push('}')
 }
 return lines.join('\n')
}
if(typeof module!=='undefined')module.exports={normalize,compile,evaluate,generate}
