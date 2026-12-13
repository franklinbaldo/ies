ALTER TABLE sim_documento ADD COLUMN nome_na_arvore TEXT NOT NULL DEFAULT '';
ALTER TABLE sim_documento ADD COLUMN observacoes TEXT NOT NULL DEFAULT '';

PRAGMA user_version = 94;
