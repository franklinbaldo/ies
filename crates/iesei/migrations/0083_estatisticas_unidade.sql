-- Relatório agregado observado em um intervalo da unidade ativa.
CREATE TABLE estatisticas_unidade (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    de TEXT NOT NULL,
    ate TEXT NOT NULL,
    processos_gerados INTEGER NOT NULL CHECK (processos_gerados >= 0),
    processos_com_tramitacao INTEGER NOT NULL CHECK (processos_com_tramitacao >= 0),
    andamentos_fechados INTEGER NOT NULL CHECK (andamentos_fechados >= 0),
    andamentos_abertos INTEGER NOT NULL CHECK (andamentos_abertos >= 0),
    tempo_medio_de_tramitacao TEXT NOT NULL CHECK (length(trim(tempo_medio_de_tramitacao)) > 0),
    documentos_gerados INTEGER CHECK (documentos_gerados >= 0),
    documentos_externos INTEGER CHECK (documentos_externos >= 0),
    PRIMARY KEY (origem, cenario, unidade, de, ate)
) STRICT;
PRAGMA user_version = 83;
