# 03 — Controle de Fluxo e Funções

## Condicionais e laços
```text
idioma português
função classificar(nota: Real) -> Texto {
    se nota >= 9.0 {
        retorne "Excelente"
    } senão se nota >= 7.0 {
        retorne "Aprovado"
    } senão {
        retorne "Recuperação"
    }
}

função principal() {
    para i em 1..=5 {
        se i == 3 { continue }
        escreva(i)
    }
}
```
- `1..5` exclui o `5`; `1..=5` inclui o `5`.
- Funções com retorno diferente de `Vazio` exigem `retorne` em todos os caminhos (`PTG-0205`).
