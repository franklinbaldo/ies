CREATE TABLE sim_bloco_linha_grupo (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    tipo TEXT NOT NULL,
    numero TEXT NOT NULL,
    id_grupo TEXT NOT NULL,
    PRIMARY KEY (origem, cenario, tipo, numero)
) STRICT;

CREATE TABLE sim_bloco_filtro_sessao (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    tipo TEXT NOT NULL,
    palavras TEXT NOT NULL,
    grupo TEXT NOT NULL,
    estados TEXT NOT NULL,
    PRIMARY KEY (origem, cenario, tipo)
) STRICT;

PRAGMA user_version = 103;
