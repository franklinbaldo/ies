CREATE TABLE sim_favorito (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    id_favorito TEXT NOT NULL,
    protocolo TEXT NOT NULL,
    tipo TEXT NOT NULL,
    usuario TEXT NOT NULL,
    data TEXT NOT NULL,
    descricao TEXT NOT NULL,
    grupo TEXT NOT NULL,
    PRIMARY KEY (origem, cenario, unidade, id_favorito)
) STRICT;

PRAGMA user_version = 100;
