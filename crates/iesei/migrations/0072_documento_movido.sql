-- Hipótese sintética: relação de saída persistente para a releitura bilateral.
CREATE TABLE sim_documento_movido (
    id_relacao INTEGER PRIMARY KEY AUTOINCREMENT,
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    id_documento TEXT NOT NULL,
    id_origem TEXT NOT NULL,
    id_destino TEXT NOT NULL,
    motivo TEXT NOT NULL CHECK(length(trim(motivo)) > 0),
    UNIQUE(origem, cenario, id_documento, id_origem),
    CHECK(id_origem <> id_destino),
    FOREIGN KEY(origem, cenario, id_documento)
        REFERENCES documento_simulado(origem, cenario, id_documento),
    FOREIGN KEY(origem, cenario, id_origem)
        REFERENCES sim_processo(origem, cenario, id_procedimento),
    FOREIGN KEY(origem, cenario, id_destino)
        REFERENCES sim_processo(origem, cenario, id_procedimento)
) STRICT;
PRAGMA user_version = 72;
