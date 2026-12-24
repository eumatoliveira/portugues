# Liga um arquivo .py do projeto à linguagem Português. Uso interno de `rode`.
# Lê os valores em JSON, chama `principal` e grava o resultado em um arquivo.
import datetime
import decimal
import importlib.util
import json
import math
import os
import sys
import traceback

try:
    import pandas as pd
except ImportError:
    pd = None


def entrar(v):
    """Uma tabela vira DataFrame. Sem o pandas, vira uma lista de dicionários."""
    if not (isinstance(v, dict) and v.get("tipo") == "tabela"):
        return v
    linhas = [[None if c == "" else c for c in linha] for linha in v["linhas"]]
    if pd is not None:
        return pd.DataFrame(linhas, columns=v["colunas"])
    return [dict(zip(v["colunas"], linha)) for linha in linhas]


def tabela(colunas, linhas):
    return {
        "tipo": "tabela",
        "colunas": [" ".join(map(str, c)).strip() if isinstance(c, tuple) else str(c) for c in colunas],
        "linhas": [[celula(c) for c in linha] for linha in linhas],
    }


def celula(v):
    r = sair(v)
    return json.dumps(r, ensure_ascii=False) if isinstance(r, (list, dict)) else "" if r is None else r


def sair(v):
    if v is None or isinstance(v, (str, bool)):
        return v
    if pd is not None:
        if isinstance(v, pd.Series):
            v = v.to_frame(name="valor" if v.name is None else v.name)
        if isinstance(v, pd.DataFrame):
            simples = isinstance(v.index, pd.RangeIndex) or (v.index.name is None and list(v.index) == sorted(v.index) and all(type(i) is int for i in v.index))
            if not simples:
                nomes = [n if n is not None else ("nome" if i == 0 else f"nome {i + 1}") for i, n in enumerate(v.index.names)]
                partes = [i if isinstance(i, tuple) else (i,) for i in v.index]
                return tabela(nomes + list(v.columns), [list(p) + list(l) for p, l in zip(partes, v.itertuples(index=False, name=None))])
            return tabela(v.columns, v.itertuples(index=False, name=None))
        if v is pd.NA or v is pd.NaT:
            return ""
    if isinstance(v, int):
        return v if abs(v) <= 2**53 - 1 else str(v)
    if isinstance(v, (float, decimal.Decimal)):
        v = float(v)
        if math.isnan(v):
            return ""
        if math.isinf(v):
            raise ValueError("O resultado tem um número infinito.")
        return v
    if isinstance(v, (datetime.date, datetime.time)):
        return v.isoformat()
    if hasattr(v, "tolist"):  # Números e listas do NumPy.
        return sair(v.tolist())
    if isinstance(v, dict):
        if v and all(isinstance(x, (list, tuple)) for x in v.values()) and len({len(x) for x in v.values()}) == 1:
            return tabela(v.keys(), zip(*v.values()))
        return tabela(["nome", "valor"], v.items())
    if isinstance(v, (list, tuple, set)):
        v = list(v)
        if v and all(isinstance(x, dict) for x in v):
            colunas = list(dict.fromkeys(k for x in v for k in x))
            return tabela(colunas, [[x.get(c) for c in colunas] for x in v])
        return ["" if x is None else sair(x) for x in v]
    return str(v)


def main():
    arquivo, pasta = sys.argv[1:3]

    def gravar(nome, valor):
        with open(os.path.join(pasta, nome), "w", encoding="utf-8") as f:
            json.dump(valor, f, ensure_ascii=False, allow_nan=False)

    valores = [entrar(v) for v in json.loads(sys.stdin.buffer.read().decode("utf-8"))]
    try:
        dados = importlib.util.spec_from_file_location("programa", arquivo)
        modulo = importlib.util.module_from_spec(dados)
        dados.loader.exec_module(modulo)
        principal = getattr(modulo, "principal", None)
        if not callable(principal):
            return gravar("erro.json", {"tipo": "principal"})
        gravar("resultado.json", sair(principal(*valores)))
    except ModuleNotFoundError as e:
        gravar("erro.json", {"tipo": "biblioteca", "nome": (e.name or str(e)).split(".")[0]})
    except Exception as e:
        linha = next((q.lineno for q in reversed(traceback.extract_tb(e.__traceback__)) if os.path.abspath(q.filename) == os.path.abspath(arquivo)), None)
        if isinstance(e, SyntaxError):
            linha = e.lineno
        gravar("erro.json", {"tipo": "codigo", "linha": linha, "mensagem": f"{type(e).__name__}: {e}"})


main()
