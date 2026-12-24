function executar(){
  let resultado = null;
  resultado = (8 + 9 + 10) / 3;
  console.log(resultado);
  return resultado;
}
module.exports={executar};
if(require.main===module) executar();
