ALTER TABLE sim_publicacao_documento ADD COLUMN id_serie_relacionada TEXT;

CREATE TABLE sim_publicacao_relacionada (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    processo TEXT NOT NULL,
    documento_origem TEXT NOT NULL,
    documento_novo INTEGER NOT NULL,
    PRIMARY KEY (origem, cenario, processo, documento_origem, documento_novo),
    FOREIGN KEY (origem, cenario, processo, documento_origem)
        REFERENCES sim_publicacao_documento (origem, cenario, processo, documento),
    FOREIGN KEY (documento_novo) REFERENCES sim_documento (id_documento) ON DELETE CASCADE
) STRICT;

PRAGMA user_version = 89;
