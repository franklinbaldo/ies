CREATE TABLE sim_desempenho_observado (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    de TEXT NOT NULL,
    ate TEXT NOT NULL,
    concluidos INTEGER NOT NULL CHECK (concluidos IN (0, 1)),
    PRIMARY KEY (origem, cenario, unidade, de, ate, concluidos)
) STRICT;

CREATE TABLE sim_desempenho_tipo (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    de TEXT NOT NULL,
    ate TEXT NOT NULL,
    concluidos INTEGER NOT NULL,
    posicao INTEGER NOT NULL,
    tipo TEXT NOT NULL,
    quantidade INTEGER NOT NULL CHECK (quantidade >= 0),
    tempo_medio TEXT NOT NULL,
    PRIMARY KEY (origem, cenario, unidade, de, ate, concluidos, posicao),
    FOREIGN KEY (origem, cenario, unidade, de, ate, concluidos)
        REFERENCES sim_desempenho_observado(origem, cenario, unidade, de, ate, concluidos)
        ON DELETE CASCADE
) STRICT;

PRAGMA user_version = 82;
