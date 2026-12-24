# Da frase ao executável

## Três etapas diferentes

Escrever em português ou inglês determina a entrada. Gerar cria a fonte técnica. Compilar usa o SDK de destino. O comando npm run executar usa o interpretador local e não aciona um compilador externo. Os identificadores internos podem permanecer em português, mas palavras reservadas e tipos seguem as regras da linguagem de saída.

## Exemplo portátil

    npm run executar -- inteiros.ptg
    npm run gerar -- inteiros.ptg
    npm run compilar -- inteiros.ptg c
    npm run compilar -- inteiros.ptg cpp
    npm run compilar -- inteiros.ptg java
    npm run compilar -- inteiros.ptg fortran
    npm run compilar -- inteiros.ptg cobol
    npm run compilar -- inteiros.ptg asm
    npm run compilar -- inteiros.ptg dotnet

Cada compilação gera uma pasta própria e informa o destino. Abra o terminal nessa pasta. Para C, C++, Fortran, COBOL e Assembly rode ./programa no Linux ou .\programa.exe no Windows, quando compatível. Para Java rode java Programa. Para C# rode dotnet bin/Release/net10.0/Programa.dll. A saída numérica esperada é 2, 42, 42, -5, 3, 2, 1, 1.

## Ferramentas usadas

- c gera programa.c com GCC em C17. cpp gera backend.cpp com G++ em C++17.
- java gera Programa.java. Use JDK 21 ou compatível. O compilador aceita javac ou o módulo jdk.compiler.
- fortran gera programa.f90 em formato livre para GNU Fortran.
- cobol gera programa.cob para GnuCOBOL em formato livre. Não produz JCL ou binários de mainframe.
- asm gera programa.s em sintaxe Intel do GNU Assembler, vinculado pelo GCC com libc. A arquitetura é Linux x86-64. Não rode em ARM ou Windows nativo.
- dotnet gera Program.cs e Programa.csproj para .NET SDK 10. C# é a linguagem e .NET fornece SDK e runtime.

Os cinco destinos inteiros aceitam somente número, soma, subtração, multiplicação, contagem, resultado e repetições. Divisão, média, texto e IA não entram nesse subconjunto. Quando necessário, projeto.js omite esses destinos e gera LIMITES.md. Use Python ou JavaScript para os recursos gerais e Python para treino.

## Prova de equivalência

    node scripts/confere.cjs c cpp java fortran cobol asm dotnet

Liste apenas os destinos instalados. O teste compila e executa o exemplo em diretório temporário e compara os oito valores numéricos. Essa validação não garante a equivalência de todos os programas possíveis.
