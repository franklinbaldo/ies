CREATE TABLE sim_reabertura_programada (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    id_procedimento TEXT NOT NULL,
    unidade TEXT NOT NULL,
    origem_agendamento TEXT NOT NULL CHECK (origem_agendamento IN ('concluir', 'enviar')),
    tipo TEXT NOT NULL CHECK (tipo IN ('data', 'dias')),
    data_programada TEXT,
    dias INTEGER,
    dias_uteis INTEGER NOT NULL CHECK (dias_uteis IN (0, 1)),
    PRIMARY KEY (origem, cenario, id_procedimento, unidade),
    FOREIGN KEY (origem, cenario, id_procedimento)
        REFERENCES processo_simulado (origem, cenario, id_procedimento)
        ON DELETE CASCADE
) STRICT;

CREATE TABLE sim_envio_notificacao (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    id_procedimento TEXT NOT NULL,
    unidade_origem TEXT NOT NULL,
    notificar_email INTEGER NOT NULL CHECK (notificar_email IN (0, 1)),
    PRIMARY KEY (origem, cenario, id_procedimento, unidade_origem),
    FOREIGN KEY (origem, cenario, id_procedimento)
        REFERENCES processo_simulado (origem, cenario, id_procedimento)
        ON DELETE CASCADE
) STRICT;

PRAGMA user_version = 96;
