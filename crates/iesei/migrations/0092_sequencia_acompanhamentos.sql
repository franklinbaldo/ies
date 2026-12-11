-- Identidades de acompanhamento permanecem consumidas depois da exclusão.
CREATE TABLE processo_acompanhamento_sequencia (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    ultimo_id INTEGER NOT NULL CHECK (ultimo_id >= 0),
    PRIMARY KEY (origem, cenario)
) STRICT;

INSERT INTO processo_acompanhamento_sequencia (origem, cenario, ultimo_id)
SELECT origem, cenario, MAX(CAST(id_acompanhamento AS INTEGER))
FROM processo_acompanhamento_linha
GROUP BY origem, cenario;

PRAGMA user_version = 92;
