ALTER TABLE sim_documento ADD COLUMN nome_na_arvore TEXT NOT NULL DEFAULT '';
ALTER TABLE sim_documento ADD COLUMN observacoes TEXT NOT NULL DEFAULT '';
ALTER TABLE sim_documento ADD COLUMN nivel_cadastrado TEXT NOT NULL DEFAULT 'publico';
ALTER TABLE sim_documento ADD COLUMN id_hipotese_legal TEXT NOT NULL DEFAULT '';
ALTER TABLE sim_documento ADD COLUMN hipotese_legal TEXT NOT NULL DEFAULT '';

PRAGMA user_version = 93;
