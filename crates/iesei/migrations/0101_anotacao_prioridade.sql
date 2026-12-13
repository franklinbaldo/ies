ALTER TABLE processo_simulado ADD COLUMN anotacao_prioridade INTEGER NOT NULL DEFAULT 0;

PRAGMA user_version = 101;
