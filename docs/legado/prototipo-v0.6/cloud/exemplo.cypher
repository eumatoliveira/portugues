MERGE (f:Frase {texto:'imprimir 1 mais 1'})
MERGE (a:Algoritmo {nome:'soma'})
MERGE (s:Saida {arquivo:'programa.c'})
MERGE (f)-[:USA]->(a)
MERGE (a)-[:GERA]->(s)
RETURN f,a,s;
