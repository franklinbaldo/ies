CREATE TABLE painel_unidade (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    quadros TEXT NOT NULL CHECK (json_valid(quadros)),
    PRIMARY KEY (origem, cenario, unidade)
) WITHOUT ROWID;

PRAGMA user_version = 79;
