# 02 — Sintaxe e Tipos

## Constantes, variáveis e inferência
```text
idioma português
constante nome = "Matheus"
variável pontos: Real = 0.0
constante notas: Lista<Real> = [8.0, 9.5, 10.0]
```

## Regras principais
- **Imutabilidade:** prefira `constante`; tentar alterar gera `PTG-0302`.
- **Divisão `/`:** sempre retorna `Real` (`7 / 2 == 3.5`).
- **Listas:** índice base `0`; lista vazia exige tipo (`constante a: Lista<Inteiro> = []`, senão `PTG-0208`).
- **Erros antes de rodar:** `ptg verificar arquivo.ptg` valida tudo e exibe códigos `PTG-XXXX`.
