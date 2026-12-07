-- Identidade tombada pela exclusão no simulador, para releitura e não reuso.
CREATE TABLE processo_excluido (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    id_procedimento TEXT NOT NULL,
    nup TEXT NOT NULL,
    unidade TEXT NOT NULL,
    PRIMARY KEY (origem, cenario, id_procedimento),
    UNIQUE (origem, cenario, nup)
) STRICT;
PRAGMA user_version = 86;
