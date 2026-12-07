CREATE TABLE sim_publicacao_documento (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    processo TEXT NOT NULL,
    documento TEXT NOT NULL,
    numero TEXT NOT NULL,
    agendamento TEXT,
    ultima_sequencia INTEGER NOT NULL CHECK (ultima_sequencia >= 0),
    tipo TEXT NOT NULL,
    veiculo TEXT NOT NULL,
    data TEXT NOT NULL,
    motivo TEXT NOT NULL,
    resumo TEXT NOT NULL,
    PRIMARY KEY (origem, cenario, processo, documento)
) STRICT;

PRAGMA user_version = 85;
