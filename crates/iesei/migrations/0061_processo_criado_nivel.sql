-- Hipótese sintética de nível/hipótese no banco descartável.
SAVEPOINT r501_nivel;
CREATE TEMP TABLE r501_a AS SELECT * FROM processo_criado_assunto;
CREATE TEMP TABLE r501_i AS SELECT * FROM processo_criado_interessado;
CREATE TEMP TABLE r501_s AS SELECT seq FROM sqlite_sequence WHERE name='processo_criado';
CREATE TABLE processo_criado_novo (
 id INTEGER PRIMARY KEY AUTOINCREMENT,
 origem TEXT NOT NULL, cenario TEXT NOT NULL, id_procedimento TEXT UNIQUE,
 id_tipo TEXT NOT NULL, especificacao TEXT NOT NULL,
 nivel INTEGER NOT NULL, observacoes TEXT NOT NULL DEFAULT '',
 hipotese_id TEXT, hipotese_nome TEXT,
 CHECK ((nivel=0 AND hipotese_id IS NULL AND hipotese_nome IS NULL)
 OR (nivel=1 AND hipotese_id IS NOT NULL AND length(hipotese_id)>0
 AND hipotese_nome IS NOT NULL AND length(trim(hipotese_nome))>0)),
 FOREIGN KEY(origem,cenario,id_tipo) REFERENCES tipo_processo_simulado(origem,cenario,id_tipo)
) STRICT;
INSERT INTO processo_criado_novo(id,origem,cenario,id_procedimento,id_tipo,especificacao,nivel,observacoes)
 SELECT id,origem,cenario,id_procedimento,id_tipo,especificacao,nivel,observacoes FROM processo_criado;
DROP TABLE processo_criado_assunto;
DROP TABLE processo_criado_interessado;
DROP TABLE processo_criado;
ALTER TABLE processo_criado_novo RENAME TO processo_criado;
-- 0044: assuntos associados ao cadastro sintético; banco reconstruível.
CREATE TABLE processo_criado_assunto (
  id_processo INTEGER NOT NULL REFERENCES processo_criado(id) ON DELETE CASCADE,
  posicao INTEGER NOT NULL CHECK(posicao >= 0),
  id_assunto TEXT NOT NULL,
  assunto TEXT NOT NULL,
  PRIMARY KEY (id_processo, posicao)
) STRICT;
CREATE TABLE processo_criado_interessado (
  id_processo INTEGER NOT NULL REFERENCES processo_criado(id) ON DELETE CASCADE,
  posicao INTEGER NOT NULL CHECK(posicao >= 0),
  id_interessado TEXT NOT NULL,
  nome TEXT NOT NULL,
  PRIMARY KEY (id_processo, posicao)
) STRICT;

INSERT INTO processo_criado_assunto SELECT * FROM r501_a;
INSERT INTO processo_criado_interessado SELECT * FROM r501_i;
DELETE FROM sqlite_sequence WHERE name='processo_criado';
INSERT INTO sqlite_sequence(name,seq) SELECT 'processo_criado',seq FROM r501_s;
DROP TABLE r501_a;
DROP TABLE r501_i;
DROP TABLE r501_s;
PRAGMA user_version = 61;
RELEASE r501_nivel;
