"""Experimento local gerado por Português 0.5. Execute com Python 3.12."""
import json
import os
for key in ("OMP_NUM_THREADS","OPENBLAS_NUM_THREADS","MKL_NUM_THREADS"):
    os.environ[key] = "1"
import numpy as np
from sklearn.datasets import load_digits, make_regression, make_blobs
from sklearn.model_selection import train_test_split
from sklearn.preprocessing import StandardScaler
from sklearn.metrics import accuracy_score, f1_score, mean_absolute_error, r2_score, silhouette_score
X, y = load_digits(return_X_y=True)
xtr, xte, ytr, yte = train_test_split(X, y, test_size=0.2, random_state=42, stratify=y)
relatorio = dict(modelo="floresta", treino=len(xtr), teste=len(xte), semente=42)
from sklearn.ensemble import RandomForestClassifier
from sklearn.pipeline import make_pipeline
modelo = make_pipeline(StandardScaler(), RandomForestClassifier(n_estimators=80, random_state=42, n_jobs=1))
modelo.fit(xtr, ytr)
pred = modelo.predict(xte)
relatorio.update(acuracia=accuracy_score(yte, pred), f1_macro=f1_score(yte, pred, average="macro"))
relatorio["amostra"] = pred[:5].tolist()
print(json.dumps(relatorio, ensure_ascii=False, allow_nan=False))
