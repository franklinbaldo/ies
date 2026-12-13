-- Synthetic link target for linked process sobrestamento (--vincular).
CREATE TABLE sim_sobrestamento_vinculo (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    id_procedimento TEXT NOT NULL,
    id_destino TEXT NOT NULL CHECK(length(id_destino) > 0),
    nup_destino TEXT NOT NULL CHECK(length(trim(nup_destino)) > 0),
    PRIMARY KEY(origem, cenario, id_procedimento),
    FOREIGN KEY(origem, cenario, id_procedimento)
        REFERENCES sim_sobrestamento(origem, cenario, id_procedimento)
        ON DELETE CASCADE
) STRICT;

PRAGMA user_version = 98;
