const catalogoIA=[
 ['linear','regressão linear','linear regression','LinearRegression()','linear_model'],
 ['logistica','regressão logística','logistic regression','LogisticRegression(max_iter=500)','linear_model'],
 ['arvore','árvore de decisão','decision tree','DecisionTreeClassifier(max_depth=8, random_state=42)','tree'],
 ['floresta','floresta aleatória','random forest','RandomForestClassifier(n_estimators=80, random_state=42, n_jobs=1)','ensemble'],
 ['knn','vizinhos mais próximos','nearest neighbors','KNeighborsClassifier(n_neighbors=5)','neighbors'],
 ['svm','svm','svm','SVC()','svm'],
 ['kmeans','agrupamento','clustering','KMeans(n_clusters=4, n_init=10, random_state=42)','cluster'],
 ['mlp','rede neural','neural network'],
 ['cnn','rede convolucional','convolutional network']
]
function identificarIA(source){
 const limpar=s=>s.normalize('NFD').replace(/[\u0300-\u036f]/g,'').trim().toLowerCase().replace(/\s+/g,' ')
 let s=limpar(source.replace(/^(language english|idioma português)\s*$/gim,''))
 if(!/^(treinar|treine|train) /.test(s))return null
 s=s.replace(/^\w+ /,'').replace(/ (com|with) pytorch$/,'')
 const row=catalogoIA.find(r=>r.slice(0,3).some(v=>limpar(v)===s))
 if(!row)throw Error('Modelo não reconhecido. Exemplo: treinar rede neural')
 return {op:'treinar',id:row[0],nome:row[1],motor:row[3]?'scikit-learn':'PyTorch',semente:42}
}
function pythonIA(step){
 const [id,_,__,est,mod]=catalogoIA.find(r=>r[0]===step.id)
 const reg=id==='linear',cluster=id==='kmeans',conv=id==='cnn'
 const head=`"""Experimento local gerado por Português 0.5. Execute com Python 3.12."""
import json
import os
for key in ("OMP_NUM_THREADS","OPENBLAS_NUM_THREADS","MKL_NUM_THREADS"):
    os.environ[key] = "1"
import numpy as np
from sklearn.datasets import load_digits, make_regression, make_blobs
from sklearn.model_selection import train_test_split
from sklearn.preprocessing import StandardScaler
from sklearn.metrics import accuracy_score, f1_score, mean_absolute_error, r2_score, silhouette_score
X, y = ${reg?'make_regression(n_samples=600, n_features=6, noise=12, random_state=42)':cluster?'make_blobs(n_samples=600, centers=4, random_state=42)':'load_digits(return_X_y=True)'}
xtr, xte, ytr, yte = train_test_split(X, y, test_size=0.2, random_state=42${reg||cluster?'':', stratify=y'})
relatorio = dict(modelo="${id}", treino=len(xtr), teste=len(xte), semente=42)
`
 const classic=est?`from sklearn.${mod} import ${est.split('(')[0]}
from sklearn.pipeline import make_pipeline
modelo = make_pipeline(StandardScaler(), ${est})
modelo.fit(xtr${cluster?'':', ytr'})
pred = modelo.predict(xte)
`:`import torch
from torch import nn
torch.manual_seed(42)
torch.set_num_threads(1)
torch.use_deterministic_algorithms(True)
def imagens(x):
    return torch.tensor(x / 16.0, dtype=torch.float32)${conv?'.reshape(-1, 1, 8, 8)':''}
dados = imagens(xtr)
alvos = torch.tensor(ytr, dtype=torch.long)
modelo = nn.Sequential(
${conv?'    nn.Conv2d(1, 12, 3, padding=1), nn.ReLU(), nn.MaxPool2d(2),\n    nn.Conv2d(12, 24, 3, padding=1), nn.ReLU(), nn.Flatten(),\n    nn.Linear(24 * 4 * 4, 32), nn.ReLU(), nn.Linear(32, 10)':'    nn.Linear(64, 64), nn.ReLU(), nn.Linear(64, 32), nn.ReLU(), nn.Linear(32, 10)'}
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
`
 const metrics=reg?'relatorio.update(mae=mean_absolute_error(yte, pred), r2=r2_score(yte, pred))':cluster?'relatorio.update(silhueta=silhouette_score(modelo[0].transform(xte), pred))':'relatorio.update(acuracia=accuracy_score(yte, pred), f1_macro=f1_score(yte, pred, average="macro"))'
 return head+classic+metrics+'\nrelatorio["amostra"] = pred[:5].tolist()\nprint(json.dumps(relatorio, ensure_ascii=False, allow_nan=False))\n'
}
if(typeof module!=='undefined')module.exports={catalogoIA,identificarIA,pythonIA}
