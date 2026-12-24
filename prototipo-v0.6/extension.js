const v=require('vscode'),m=require('./motor'),buscar=require('./busca')
const window={acervo:JSON.parse(require('fs').readFileSync(__dirname+'/indice.js','utf8').slice(14,-1))}
const docs=window.acervo
exports.activate=ctx=>{
 const add=x=>ctx.subscriptions.push(x),w=v.window
 let timer,cache=new Map()
 const hint=v.window.createTextEditorDecorationType({after:{color:new v.ThemeColor('editorCodeLens.foreground'),margin:'0 0 0 2em'}})
 add(hint)
 function show(e,trigger){
 if(!e||e.document.languageId!=='ptg')return
 let line=e.document.lineAt(e.selection.active.line),s=line.text
 try{
 if(trigger&&e.document.getText().length<=5000){
 const k=e.document.uri.toString()
 try{cache.set(k,require('./projeto').build(e.document.getText()))}catch{cache.delete(k)}
 }
 let plan=m.compile(e.document.getText().replace(/^(crie uma janela|create a window) .+$/im,'').split(/\r?\n/).slice(0,line.lineNumber+1).join('\n'))
 let d=buscar(docs,m.normalize(s))[0]
 e.setDecorations(hint,s.trim()?[{range:line.range,renderOptions:{after:{contentText:'→ '+String(m.evaluate(plan).preview.at(-1)).slice(0,50)+(d?'   ·   '+d.file:'')}}}]:[])
 if(trigger&&s.trim()&&!/^(treine|treinar|train|imprimir|print|escreva|repita|repeat|idioma|language) /i.test(s)&&e.selection.active.isEqual(line.range.end))v.commands.executeCommand('editor.action.triggerSuggest')
 }catch{e.setDecorations(hint,[])}
 }
 add(v.workspace.onDidChangeTextDocument(x=>{
 let e=w.activeTextEditor;if(!e||e.document!==x.document)return
 clearTimeout(timer);timer=setTimeout(()=>{if(w.activeTextEditor===e)show(e,true)},450)
 }))
 add(w.onDidChangeTextEditorSelection(x=>show(x.textEditor,false)))
 add(v.languages.registerCompletionItemProvider('ptg',{provideCompletionItems(doc,pos){
 let line=doc.lineAt(pos.line),s=line.text
 if(!s.trim()||/^(treine|treinar|train|imprimir|print|escreva|repita|repeat|idioma|language) /i.test(s)||!pos.isEqual(line.range.end))return []
 try{m.compile(doc.getText().replace(/^(crie uma janela|create a window) .+$/im,'').split(/\r?\n/).slice(0,pos.line+1).join('\n'))}catch{return []}
 let en=/^language english/im.test(doc.getText())||/\b(plus|minus|times|divided by)\b/i.test(s)
 return (en?['Keep typing','Print result']:['Continuar digitando','Imprimir resultado']).map((label,i)=>{
 let item=new v.CompletionItem(label,v.CompletionItemKind.Snippet)
 item.range=line.range;item.insertText=(i?(en?'print ':'imprimir '):'')+s;item.filterText=s;item.sortText=String(i);return item})
 }}))
 add(v.workspace.onDidCloseTextDocument(doc=>cache.delete(doc.uri.toString())))
 add(v.commands.registerCommand('ptg.projeto',async()=>{
 const e=w.activeTextEditor
 if(!e||e.document.languageId!=='ptg')return
 try{
 const source=e.document.getText(),items=require('./projeto').build(source)
 const folder=await w.showOpenDialog({canSelectFolders:true,canSelectFiles:false,canSelectMany:false,openLabel:'Gerar '+Object.keys(items).length+' arquivos em nova pasta'})
 if(folder&&folder[0].scheme==='file'&&source===e.document.getText()){
 let dir=require('./projeto').save(source,folder[0].fsPath)
 w.showInformationMessage('Gerado em '+dir)
 }
 }catch(err){w.showErrorMessage(err.message)}
 }))
 add(v.commands.registerCommand('ptg.previa',async()=>{
 let e=w.activeTextEditor;if(!e)return
 try{
 let files=cache.get(e.document.uri.toString())
 if(!files||files['entrada.ptg']!==e.document.getText())files=require('./projeto').build(e.document.getText())
 let key=await w.showQuickPick(Object.keys(files))
 if(key)w.showTextDocument(await v.workspace.openTextDocument({content:files[key]}),v.ViewColumn.Beside)
 }catch(err){w.showWarningMessage(err.message)}
 }))
 for(let cmd of ['gerar','guia','corrigir'])add(v.commands.registerCommand('ptg.'+cmd,async()=>{
 let e=w.activeTextEditor
 if(!e||e.document.languageId!=='ptg')return w.showInformationMessage('Abra um arquivo .ptg')
 let doc=e.document,version=doc.version,line=doc.lineAt(e.selection.active.line),d=buscar(docs,m.normalize(line.text))[0]
 try{
 if(cmd==='guia')return d?v.env.openExternal(v.Uri.joinPath(ctx.extensionUri,'documentos',d.file)):w.showInformationMessage('Nenhum guia encontrado')
 if(cmd==='gerar'){
 let plan=m.compile(doc.getText()),lang=await w.showQuickPick(plan[0]?.op==='treinar'?['Python','YAML']:['TypeScript','JavaScript','Python','C++','R','Java','YAML','C','C#','COBOL','Fortran','Assembly'])
 if(!lang)return
 let ext={TypeScript:'ts',JavaScript:'js',Python:'py','C++':'cpp',R:'R',Java:'java',YAML:'yaml',C:'c','C#':'cs',Fortran:'f90',COBOL:'cob',Assembly:'s'}[lang]
 let target=await w.showSaveDialog({defaultUri:v.Uri.joinPath(doc.uri,'..','backend.'+ext)})
 if(target&&target.path.endsWith('.'+ext)&&doc.version===version)await v.workspace.fs.writeFile(target,Buffer.from(m.generate(plan,lang)))
 return
 }
 if(!line.text.trim()||line.text.length>250)throw Error('Escolha uma linha com 1 a 250 caracteres')
 let res=await fetch('http://127.0.0.1:11434/api/generate',{method:'POST',redirect:'error',signal:AbortSignal.timeout(30000),headers:{'Content-Type':'application/json'},body:JSON.stringify({model:'qwen2.5-coder:0.5b',stream:false,options:{temperature:0,num_predict:80},prompt:'Corrija a linha em português. Devolva só uma linha sem explicação. Exemplos: 1 mais 1 ou imprimir 2 vezes 3 ou repita 3 vezes imprimir oi. Guia: '+(d?.text.slice(0,450)||'')+' Linha: '+JSON.stringify(line.text)})})
 if(!res.ok)throw Error('Verifique o Ollama e o modelo instalado')
 let s=(await res.json()).response.trim()
 if(!s||/[\r\n]/.test(s)||s.length>250)throw Error('Sugestão inválida')
 let lines=doc.getText().split(/\r?\n/);lines[line.lineNumber]=s;m.compile(lines.join('\n'))
 if(await w.showInformationMessage('Sugestão: '+s,{modal:true},'Aplicar')==='Aplicar'&&doc.version===version&&w.activeTextEditor===e)await e.edit(b=>b.replace(line.range,s))
 }catch(err){w.showWarningMessage('Português • '+err.message)}
 }))
}
