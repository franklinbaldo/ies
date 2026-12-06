ALTER TABLE sim_lupa_unidade_lista
    ADD COLUMN paginada INTEGER NOT NULL DEFAULT 0 CHECK (paginada IN (0, 1));
PRAGMA user_version = 55;
