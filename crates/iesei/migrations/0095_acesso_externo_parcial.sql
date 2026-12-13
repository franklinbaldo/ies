CREATE TABLE sim_processo_acesso_externo_documento (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    id_procedimento TEXT NOT NULL,
    unidade TEXT NOT NULL,
    id_acesso TEXT NOT NULL,
    id_documento TEXT NOT NULL,
    PRIMARY KEY (origem, cenario, id_procedimento, unidade, id_acesso, id_documento),
    FOREIGN KEY (origem, cenario, id_procedimento, unidade)
        REFERENCES sim_processo_acesso_externo (origem, cenario, id_procedimento, unidade)
        ON DELETE CASCADE
) STRICT;

PRAGMA user_version = 95;
