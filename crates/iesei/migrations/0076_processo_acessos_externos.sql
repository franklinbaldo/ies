CREATE TABLE sim_processo_acesso_externo (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    id_procedimento TEXT NOT NULL,
    unidade TEXT NOT NULL,
    PRIMARY KEY (origem, cenario, id_procedimento, unidade),
    FOREIGN KEY (origem, cenario, id_procedimento)
        REFERENCES sim_processo(origem, cenario, id_procedimento)
        ON DELETE CASCADE
) STRICT;

CREATE TABLE sim_processo_acesso_externo_item (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    id_procedimento TEXT NOT NULL,
    unidade TEXT NOT NULL,
    posicao INTEGER NOT NULL CHECK (posicao >= 0),
    id_acesso TEXT NOT NULL,
    destinatario TEXT NOT NULL,
    email TEXT NOT NULL,
    unidade_que_liberou TEXT NOT NULL,
    liberada_em TEXT NOT NULL,
    validade TEXT NOT NULL,
    visualizacao TEXT NOT NULL,
    cancelada_em TEXT NOT NULL,
    PRIMARY KEY (origem, cenario, id_procedimento, unidade, posicao),
    UNIQUE (origem, cenario, id_procedimento, unidade, id_acesso),
    FOREIGN KEY (origem, cenario, id_procedimento, unidade)
        REFERENCES sim_processo_acesso_externo(origem, cenario, id_procedimento, unidade)
        ON DELETE CASCADE
) STRICT;

PRAGMA user_version = 76;

