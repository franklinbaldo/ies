CREATE TABLE sim_grupo_bloco_catalogo (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    PRIMARY KEY (origem, cenario, unidade)
) STRICT;

CREATE TABLE sim_grupo_bloco (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    id_grupo TEXT NOT NULL,
    nome TEXT NOT NULL,
    PRIMARY KEY (origem, cenario, unidade, id_grupo),
    FOREIGN KEY (origem, cenario, unidade)
        REFERENCES sim_grupo_bloco_catalogo(origem, cenario, unidade)
        ON DELETE CASCADE
) STRICT;

PRAGMA user_version = 78;
