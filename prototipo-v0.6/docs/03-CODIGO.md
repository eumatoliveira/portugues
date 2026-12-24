# Como alterar o código com segurança

## Siga uma frase de ponta a ponta

Em imprimir 4 mais 5, compile lê a linha, remove o verbo e cria uma instrução com op mais, a 4, b 5, n 1 e print verdadeiro. evaluate calcula 9 e registra duas listas, preview e out. generate transforma a mesma instrução em código no idioma técnico de destino. O YAML representa os dados intermediários. Nenhum texto do usuário é avaliado como JavaScript.

## Mapa de manutenção

- package.json e package-lock.json controlam comandos, versão e pacote. Atualize juntos. O campo main aponta à extensão. exports separa a API Node.
- bin/ptg.cjs interpreta argumentos, serve o portal em loopback e copia arquivos para projetos novos. Ao incluir módulos novos, confira a lista de cópia e a lista files de package.json.
- motor.js concentra normalize, compile, evaluate e generate. O navegador lê o mesmo arquivo que o Node. Não use APIs de sistema sem protegê-las no navegador.
- nativos.js recebe o plano inteiro e emite programas compatíveis com cada compilador. Laços usam um contador iniciado em zero. A opção Assembly usa ABI System V para Linux x86-64.
- projeto.js monta um mapa entre caminhos e conteúdo. build não grava nada. save cria uma pasta inédita e usa escrita exclusiva. Não concatene o texto do usuário em um caminho.
- ia/modelos.js associa frases PT e EN ao identificador do algoritmo. pythonIA gera um script completo. ia/exemplos contém pares de fonte e saída esperada. ia/testar.py treina e compara as saídas.
- extension.js integra o VS Code. show calcula a prévia, o provedor propõe imprimir ou continuar e os comandos geram arquivos. O comando corrigir é a única integração com Ollama. A última versão do documento é conferida antes de aplicar alterações.
- index.html contém a interface, os eventos e o download. refresh chama o motor. Ao acrescentar destinos, mantenha as opções e as extensões na mesma ordem.
- busca.js ordena páginas por palavras e operações. indexar.py lê documentos e recria indice.js. portugol.py recria fontes.js. Não edite índices derivados à mão.
- scripts/site.cjs prepara a distribuição estática. scripts/compilar.cjs seleciona compiladores. scripts/confere.cjs executa o caso de referência. scripts/servicos.cjs controla o ambiente de dados.
- testes.js cobre regras e autocomplete simulado. scripts/contrato.cjs valida o projeto inicial. verificar.py compara destinos da linha 0.5. As pastas .github e os arquivos do GitLab descrevem a automação.

## Exercício prático de extensão

Para aceitar o sinônimo mostre, comece em testes.js com a comparação abaixo. O teste deve falhar antes da alteração.

    a.deepEqual(m.compile('mostre 4 mais 5'), m.compile('imprimir 4 mais 5'))

No início de normalize, antes da tradução dos comandos, adicione a substituição abaixo. Ela só altera o início da linha.

    s = s.replace(/^mostre /i, 'imprimir ')

Rode npm test. Verifique que imprimir texto mostre 4 continua sendo uma mensagem. Teste também mostre dentro de uma repetição. Para esse caso, altere a normalização do trecho interno v. Atualize as exceções de autocomplete em extension.js e documente o sinônimo em LINGUAGEM.md. Não precisa editar os compiladores quando o plano é idêntico.

## Para uma operação inteiramente nova

Defina entradas, limites, saída e erro primeiro. Adicione sintaxe bilíngue, validação e avaliação. Implemente cada emissor ou recuse o destino explicitamente. Inclua testes de fronteira, exemplos e regressão. Compare o resultado de um programa real com um valor esperado escrito à mão. Um PDF novo, por si só, não altera o interpretador.
