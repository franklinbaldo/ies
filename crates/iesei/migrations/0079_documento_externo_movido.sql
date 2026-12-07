-- Relação externa separada: o rowid pertence a externo_documento.
CREATE UNIQUE INDEX externo_documento_escopo_id ON externo_documento(origem, cenario, id);
CREATE TABLE sim_documento_externo_movido (
    id_relacao INTEGER PRIMARY KEY AUTOINCREMENT,
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    id_documento INTEGER NOT NULL,
    id_origem TEXT NOT NULL,
    id_destino TEXT NOT NULL,
    tipo TEXT NOT NULL,
    motivo TEXT NOT NULL CHECK(length(trim(motivo)) > 0),
    UNIQUE(origem, cenario, id_documento, id_origem),
    CHECK(id_origem <> id_destino),
    FOREIGN KEY(origem, cenario, id_documento)
        REFERENCES externo_documento(origem, cenario, id),
    FOREIGN KEY(origem, cenario, id_origem)
        REFERENCES sim_processo(origem, cenario, id_procedimento),
    FOREIGN KEY(origem, cenario, id_destino)
        REFERENCES sim_processo(origem, cenario, id_procedimento)
) STRICT;
PRAGMA user_version = 79;
