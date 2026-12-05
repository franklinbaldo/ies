-- 0044: assuntos associados ao cadastro sintético; banco reconstruível.
CREATE TABLE processo_criado_assunto (
  id_processo INTEGER NOT NULL REFERENCES processo_criado(id) ON DELETE CASCADE,
  posicao INTEGER NOT NULL CHECK(posicao >= 0),
  id_assunto TEXT NOT NULL,
  assunto TEXT NOT NULL,
  PRIMARY KEY (id_processo, posicao)
) STRICT;
PRAGMA user_version = 44;
