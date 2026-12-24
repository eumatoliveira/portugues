# Arquitetura

1. extension.js observa o documento .ptg. Após uma pausa de 450 ms, monta uma representação dos arquivos em memória. O comando de inspeção mostra uma cópia. O gerador grava somente em pasta nova escolhida pelo usuário.
2. motor.js normaliza vocabulário PT/EN, interpreta instruções, rejeita operações inválidas e gera uma lista de objetos. Cada objeto contém op, n, print e os operandos necessários. O YAML é uma exportação da lista. Não é carregado nem executado.
3. evaluate calcula a prévia. generate emite destinos independentes. projeto.js cria executar em Node, arquivos alternativos, teste, documentação, Dockerfile e, quando solicitado, uma janela. Não há execução automática de código externo.
4. indice.js contém texto e hash dos PDFs. busca.js ranqueia por palavras e dá prioridade a algumas operações. A consulta orienta a leitura e a sugestão local. Alterar o PDF não muda as regras executáveis. fontes.js cataloga os arquivos do Portugol. O HTML aponta para exemplos de tópicos oficiais. A extensão consulta os guias PDF.
5. O laboratório HTML carrega motor.js e nativos.js diretamente. Mantenha sincronismo com o notebook e rode testes antes de publicar. A versão atual não usa servidor de rede para o editor.

## Ampliar o acervo

Guarde uma cópia anterior de indice.js. Use PDFs de texto confiáveis na pasta documentos. Na raiz, com Python instalado, rode py -m venv .venv, depois .\.venv\Scripts\python.exe -m pip install PyMuPDF e .\.venv\Scripts\python.exe indexar.py. Verifique a licença do PyMuPDF para distribuição. Reabra o editor. Arquivos digitalizados sem texto exigem OCR prévio. Mantenha o acervo pequeno pois todo o índice é carregado em memória.

## Decisões

Gerar Node primeiro facilita a comparação com a prévia. Os demais destinos não são servidores independentes. A IA sugere apenas reparos e nunca define permissões. A documentação fica fora da área executada. Geração em pasta nova evita destruir personalizações. A reversão consiste em voltar ao .ptg e à pasta anterior.
