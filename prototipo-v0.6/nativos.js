function nativo(plano,lang){
 const op={mais:'+',menos:'-',vezes:'*'}
 if(!plano.length||plano.some(x=>!['numero','resultado','contar','mais','menos','vezes'].includes(x.op)))throw Error('Este destino aceita inteiros, soma, subtração, multiplicação, contagem e repetição.')
 const asm=lang==='Assembly',fort=lang==='Fortran',cob=lang==='COBOL',cs=lang==='C#'
 const lines=[asm?`.intel_syntax noprefix
.section .rodata
fmt: .asciz "%ld\\n"
.text
.globl main
main:
 push rbp
 mov rbp,rsp
 sub rsp,16
 mov QWORD PTR [rbp-8],0`:fort?`program principal
 implicit none
 integer(kind=8) :: resultado, i
 resultado=0`:cob?`identification division.
program-id. Principal.
data division.
working-storage section.
01 resultado pic s9(15) comp-3 value zero.
01 contador pic 9(5).
01 saida pic -(15)9.
procedure division.`:cs?'using System;\nlong resultado=0;':'#include <stdio.h>\nint main(void) {\nlong long resultado=0;']
 plano.forEach(({op:t,a,b,n,d,print},k)=>{
 if(asm){
 lines.push(' mov QWORD PTR [rbp-16],0','.L'+k+':')
 if(t!=='resultado'){
 lines.push(' mov rax,'+a)
 if(op[t])lines.push(' '+({mais:'add',menos:'sub',vezes:'imul'})[t]+' rax,'+b)
 if(t==='contar')lines.push((d===1?' add':' sub')+' rax,QWORD PTR [rbp-16]')
 lines.push(' mov QWORD PTR [rbp-8],rax')
 }
 if(print)lines.push(' mov rsi,QWORD PTR [rbp-8]',' lea rdi,[rip+fmt]',' xor eax,eax',' call printf@PLT')
 lines.push(' inc QWORD PTR [rbp-16]',' cmp QWORD PTR [rbp-16],'+n,' jl .L'+k)
 return
 }
 const num=v=>String(v)+(fort?'_8':cob?'':cs?'L':'LL')
 let expr=num(a)
 if(op[t])expr+=' '+op[t]+' '+num(b)
 if(t==='contar')expr+=(d===1?' + ':' - ')+(cob?'contador':'i')
 lines.push(fort?' do i=0,'+(n-1):cob?' perform varying contador from 0 by 1 until contador >= '+n:' for ('+(cs?'long':'long long')+' i=0;i<'+n+';i++){')
 if(t!=='resultado')lines.push('  '+(cob?'compute ':'')+'resultado = '+expr+(fort||cob?'':';'))
 if(print)lines.push(fort?"  print '(I0)', resultado":cob?'  move resultado to saida\n  display function trim(saida)':cs?'  Console.WriteLine(resultado);':'  printf("%lld\\n",resultado);')
 lines.push(fort?' end do':cob?' end-perform':' }')
 })
 lines.push(asm?' xor eax,eax\n leave\n ret\n.section .note.GNU-stack,"",@progbits':fort?'end program principal':cob?' stop run.':cs?'':'return 0;\n}')
 return lines.join('\n')+'\n'
}
if(typeof module!=='undefined')module.exports=nativo
