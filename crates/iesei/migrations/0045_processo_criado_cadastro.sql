-- 0045: dados cadastrais de leitura no banco descartavel, sem POST novo.
ALTER TABLE processo_criado ADD COLUMN observacoes TEXT NOT NULL DEFAULT '';

CREATE TABLE processo_criado_interessado (
  id_processo INTEGER NOT NULL REFERENCES processo_criado(id) ON DELETE CASCADE,
  posicao INTEGER NOT NULL CHECK(posicao >= 0),
  id_interessado TEXT NOT NULL,
  nome TEXT NOT NULL,
  PRIMARY KEY (id_processo, posicao)
) STRICT;
PRAGMA user_version = 45;
