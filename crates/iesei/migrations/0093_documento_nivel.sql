-- Nível de acesso e hipótese legal persistidos para documentos simulados.
CREATE TABLE sim_documento_nivel (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    natureza TEXT NOT NULL CHECK (natureza IN ('I', 'E')),
    id_documento INTEGER NOT NULL,
    nivel INTEGER NOT NULL CHECK (nivel IN (0, 1)),
    hipotese_id TEXT,
    hipotese_nome TEXT,
    PRIMARY KEY (origem, cenario, natureza, id_documento),
    CHECK (
        (nivel = 0 AND hipotese_id IS NULL AND hipotese_nome IS NULL)
        OR (nivel = 1 AND hipotese_id IS NOT NULL AND hipotese_nome IS NOT NULL)
    )
) STRICT;

PRAGMA user_version = 93;
