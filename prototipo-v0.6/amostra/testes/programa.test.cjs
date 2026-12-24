const assert=require('node:assert/strict');
const {executar}=require('../src/logica/programa.cjs');
assert.equal(executar(),9);
