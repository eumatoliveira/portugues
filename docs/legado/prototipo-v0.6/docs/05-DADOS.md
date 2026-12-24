# Neo4j, PostgreSQL, Redis e Supabase

## Ambiente local opcional

Requer Docker Compose v2 e Docker ativo. Os comandos criam cloud/.env com senhas aleatórias quando não existe. Não envie esse arquivo ao Git nem copie para o site. Use somente em ambiente de desenvolvimento individual. O acesso ao daemon Docker pode revelar variáveis dos contêineres.

    npm run servicos -- validar
    npm run servicos -- iniciar neo4j
    npm run servicos -- status

Para iniciar os três serviços, retire neo4j do final do comando. Verifique se as portas estão livres. O primeiro início baixa imagens e pode demorar. Se houver falha, use docker compose -f cloud/compose.yaml logs --tail 40 e remova credenciais antes de compartilhar.

## Grafo de rastreabilidade

Abra http://127.0.0.1:7474 e conecte a bolt://127.0.0.1:7687. Use o usuário neo4j e o valor PTG_NEO4J de cloud/.env. Cole cloud/exemplo.cypher na interface. Ele cria ou reutiliza três nós e duas relações. Depois execute

    MATCH (f:Frase)-[:USA]->(a:Algoritmo)-[:GERA]->(s:Saida)
    RETURN f.texto, a.nome, s.arquivo;

Resultado esperado para o exemplo: imprimir 1 mais 1, soma e programa.c. O grafo é demonstrativo. O compilador não registra frases no banco automaticamente.

## Dados relacionais e cache

O PostgreSQL fica na porta local 5433. Banco e usuário se chamam portugues. A senha é PTG_PG. O SQL de inicialização cria a tabela conversoes apenas no primeiro início de um volume vazio. Verifique com o comando

    docker compose -f cloud/compose.yaml exec postgres psql -U portugues -d portugues -c "SELECT count(*) FROM conversoes;"

Redis fica na porta 6380. Para testar a conexão, use redis-cli -h 127.0.0.1 -p 6380 --askpass e envie PING. Não trate o cache como persistência de dados críticos.

## Encerramento e integridade

Use npm run servicos -- parar. O comando preserva os volumes nomeados de Neo4j e PostgreSQL. Guarde as senhas com os volumes e teste restauração antes de usar dados relevantes. Não use este Compose como produção. Ele compartilha um único nome de projeto local entre cópias da linguagem.

## Supabase em laboratório separado

Depois do perfil web, use npm --prefix cloud run supabase -- init e depois npm --prefix cloud run supabase -- start. O ambiente usa Docker, baixa imagens e cria configuração sob cloud. Confira as portas, mantenha chaves de serviço no servidor e use stop no fim. Não vincule um projeto remoto para testar a linguagem.
