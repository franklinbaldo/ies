CREATE TABLE sim_grupo_favorito (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    id_grupo TEXT NOT NULL CHECK (id_grupo <> '' AND id_grupo NOT GLOB '*[^0-9]*'),
    nome TEXT NOT NULL CHECK (nome <> ''),
    PRIMARY KEY (origem, cenario, unidade, id_grupo),
    UNIQUE (origem, cenario, unidade, nome)
) STRICT;

PRAGMA user_version = 106;
