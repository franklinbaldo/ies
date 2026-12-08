CREATE TABLE IF NOT EXISTS sim_base_conhecimento (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    observacao TEXT NOT NULL,
    PRIMARY KEY (origem, cenario)
);

PRAGMA user_version = 91;
