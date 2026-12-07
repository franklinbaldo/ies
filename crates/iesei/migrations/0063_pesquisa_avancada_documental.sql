-- Zero explícito da pesquisa de documentos gerados, restrita por órgão e data de geração.
CREATE TABLE IF NOT EXISTS pesquisa_avancada_documental_zero (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    orgaos TEXT NOT NULL,
    q TEXT NOT NULL CHECK (length(q) > 0),
    data_inicio TEXT NOT NULL CHECK (length(data_inicio) > 0),
    data_fim TEXT NOT NULL CHECK (length(data_fim) > 0),
    PRIMARY KEY (origem, cenario, unidade, orgaos, q, data_inicio, data_fim)
) STRICT;

PRAGMA user_version = 63;
