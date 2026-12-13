ALTER TABLE processo_criado ADD COLUMN prioridade_id TEXT;
ALTER TABLE processo_criado ADD COLUMN prioridade_nome TEXT;

PRAGMA user_version = 104;
