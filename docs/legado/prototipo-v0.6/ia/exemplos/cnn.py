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
relatorio = dict(modelo="cnn", treino=len(xtr), teste=len(xte), semente=42)
import torch
from torch import nn
torch.manual_seed(42)
torch.set_num_threads(1)
torch.use_deterministic_algorithms(True)
def imagens(x):
    return torch.tensor(x / 16.0, dtype=torch.float32).reshape(-1, 1, 8, 8)
dados = imagens(xtr)
alvos = torch.tensor(ytr, dtype=torch.long)
modelo = nn.Sequential(
    nn.Conv2d(1, 12, 3, padding=1), nn.ReLU(), nn.MaxPool2d(2),
    nn.Conv2d(12, 24, 3, padding=1), nn.ReLU(), nn.Flatten(),
    nn.Linear(24 * 4 * 4, 32), nn.ReLU(), nn.Linear(32, 10)
)
otimizador = torch.optim.Adam(modelo.parameters(), lr=0.003)
criterio = nn.CrossEntropyLoss()
modelo.train()
for epoca in range(12):
    for idx in torch.randperm(len(dados)).split(64):
        otimizador.zero_grad()
        perda = criterio(modelo(dados[idx]), alvos[idx])
        perda.backward()
        otimizador.step()
modelo.eval()
with torch.inference_mode():
    pred = modelo(imagens(xte)).argmax(dim=1).numpy()
relatorio.update(epocas=12, torch=str(torch.__version__))
relatorio.update(acuracia=accuracy_score(yte, pred), f1_macro=f1_score(yte, pred, average="macro"))
relatorio["amostra"] = pred[:5].tolist()
print(json.dumps(relatorio, ensure_ascii=False, allow_nan=False))
