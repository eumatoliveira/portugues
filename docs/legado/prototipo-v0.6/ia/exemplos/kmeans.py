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
X, y = make_blobs(n_samples=600, centers=4, random_state=42)
xtr, xte, ytr, yte = train_test_split(X, y, test_size=0.2, random_state=42)
relatorio = dict(modelo="kmeans", treino=len(xtr), teste=len(xte), semente=42)
from sklearn.cluster import KMeans
from sklearn.pipeline import make_pipeline
modelo = make_pipeline(StandardScaler(), KMeans(n_clusters=4, n_init=10, random_state=42))
modelo.fit(xtr)
pred = modelo.predict(xte)
relatorio.update(silhueta=silhouette_score(modelo[0].transform(xte), pred))
relatorio["amostra"] = pred[:5].tolist()
print(json.dumps(relatorio, ensure_ascii=False, allow_nan=False))
