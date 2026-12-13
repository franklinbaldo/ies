ALTER TABLE sim_documento ADD COLUMN numero_documento TEXT NOT NULL DEFAULT '';
ALTER TABLE sim_documento ADD COLUMN data_elaboracao TEXT NOT NULL DEFAULT '';

PRAGMA user_version = 102;
