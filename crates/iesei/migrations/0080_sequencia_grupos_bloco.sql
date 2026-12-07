CREATE TABLE sim_grupo_bloco_sequencia (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    maior_id INTEGER NOT NULL CHECK (maior_id >= 0),
    PRIMARY KEY (origem, cenario)
) STRICT;

INSERT OR IGNORE INTO sim_grupo_bloco_sequencia
SELECT origem, cenario, MAX(CAST(id_grupo AS INTEGER))
FROM sim_grupo_bloco
GROUP BY origem, cenario;

PRAGMA user_version = 80;
