-- A lupa integral é independente da oferta do autocomplete.
CREATE TABLE sim_lupa_unidade_lista (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    PRIMARY KEY (origem, cenario, unidade),
    FOREIGN KEY (origem, cenario, unidade) REFERENCES sim_grupo_envio_catalogo
) STRICT;
CREATE TABLE sim_lupa_unidade (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    id TEXT NOT NULL CHECK (id <> ''),
    sigla TEXT NOT NULL CHECK (sigla <> ''),
    descricao TEXT NOT NULL,
    orgao TEXT NOT NULL,
    posicao INTEGER NOT NULL CHECK (posicao >= 0),
    PRIMARY KEY (origem, cenario, unidade, id),
    UNIQUE (origem, cenario, unidade, posicao),
    FOREIGN KEY (origem, cenario, unidade) REFERENCES sim_lupa_unidade_lista
) STRICT;
PRAGMA user_version = 51;
