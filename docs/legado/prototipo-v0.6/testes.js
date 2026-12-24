const a=require('node:assert/strict'),m=require('./motor'),b=require('./busca'),fs=require('fs')
let docs=JSON.parse(fs.readFileSync(__dirname+'/indice.js','utf8').slice(14,-1))
for(let [q,k] of [['1+1','01'],['3 vezes 4','01'],['repita 4 vezes','02'],['média de 1 2','04']])a.ok(b(docs,q)[0].file.startsWith(k),q)
for(let q of ['1+1','1 mais e 1 igual','1 mais 1'])a.deepEqual(m.evaluate(m.compile(q)),{preview:[2],out:[]})
for(let q of ['1 dividido por 0','repita 9999 vezes imprimir oi','1 mais'])a.throws(()=>m.compile(q))
let p=m.compile(fs.readFileSync(__dirname+'/exemplo.ptg','utf8'))
a.deepEqual(m.evaluate(p).out,[2,9])
for(let l of ['Python','TypeScript','JavaScript','R','C++','YAML'])a.ok(m.generate(p,l).length)
let provider
const mock={window:{createTextEditorDecorationType(){},onDidChangeTextEditorSelection(){}},ThemeColor:class{},workspace:{onDidCloseTextDocument(){},onDidChangeTextDocument(){}},languages:{registerCompletionItemProvider(_,x){provider=x}},commands:{registerCommand(){}},CompletionItem:class{},CompletionItemKind:{}}
const mod=require('module'),old=mod._load
mod._load=(name,...args)=>name==='vscode'?mock:old(name,...args)
require('./extension').activate({subscriptions:[]})
mod._load=old
let choices=provider.provideCompletionItems({lineAt:()=>({text:'1+1',range:{}}),getText:()=>'1+1'},{line:0,isEqual:()=>true})
a.deepEqual(choices.map(x=>x.insertText),['1+1','imprimir 1+1'])
console.log('OK')
const g=require('./projeto')
a.deepEqual(m.compile(fs.readFileSync(__dirname+'/english.ptg','utf8')),p)
a.ok(g.build('crie uma janela <b>teste</b>\nimprimir 1 mais 1')['desktop/index.html'].includes('&lt;b&gt;'))
a.throws(()=>g.build('apagar todos os arquivos'))
for(const [id,pt,en] of require('./ia/modelos').catalogoIA){
 const treino=m.compile('treinar '+pt)
 a.deepEqual(treino,m.compile('train '+en))
 a.equal(m.generate(treino,'Python'),fs.readFileSync(__dirname+'/ia/exemplos/'+id+'.py','utf8'))
 a.throws(()=>m.generate(treino,'Java'))
}
a.throws(()=>m.compile('treinar inexistente'))
console.log('IA PT/EN OK')
