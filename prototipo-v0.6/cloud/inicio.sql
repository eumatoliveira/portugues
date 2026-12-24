CREATE TABLE IF NOT EXISTS conversoes (
  id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  algoritmo text NOT NULL,
  destino text NOT NULL,
  criado_em timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP
);
