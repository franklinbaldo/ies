CREATE TABLE sim_grupo_contato_catalogo (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    ultimo_id INTEGER NOT NULL CHECK (ultimo_id >= 0),
    PRIMARY KEY (origem, cenario, unidade)
) STRICT;

CREATE TABLE sim_grupo_contato (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    id_grupo TEXT NOT NULL,
    nome TEXT NOT NULL,
    descricao TEXT NOT NULL,
    PRIMARY KEY (origem, cenario, unidade, id_grupo),
    FOREIGN KEY (origem, cenario, unidade) REFERENCES sim_grupo_contato_catalogo
) STRICT;

CREATE TABLE sim_grupo_contato_membro (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    id_grupo TEXT NOT NULL,
    posicao INTEGER NOT NULL CHECK (posicao > 0),
    id_contato TEXT NOT NULL,
    nome TEXT NOT NULL,
    PRIMARY KEY (origem, cenario, unidade, id_grupo, posicao),
    UNIQUE (origem, cenario, unidade, id_grupo, id_contato),
    FOREIGN KEY (origem, cenario, unidade, id_grupo)
        REFERENCES sim_grupo_contato ON DELETE CASCADE
) STRICT;

PRAGMA user_version = 84;
