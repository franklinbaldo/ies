-- Catálogo sintético de grupos de e-mail e endereços, por unidade.
CREATE TABLE sim_grupo_email_catalogo (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    proximo_id INTEGER NOT NULL DEFAULT 1 CHECK (proximo_id > 0),
    PRIMARY KEY (origem, cenario, unidade)
) STRICT;
CREATE TABLE sim_grupo_email (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    id_grupo TEXT NOT NULL,
    nome TEXT NOT NULL,
    descricao TEXT NOT NULL,
    PRIMARY KEY (origem, cenario, unidade, id_grupo),
    FOREIGN KEY (origem, cenario, unidade) REFERENCES sim_grupo_email_catalogo
) STRICT;
CREATE TABLE sim_grupo_email_membro (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    id_grupo TEXT NOT NULL,
    posicao INTEGER NOT NULL CHECK (posicao > 0),
    email TEXT NOT NULL CHECK (email <> ''),
    descricao TEXT NOT NULL CHECK (descricao <> ''),
    PRIMARY KEY (origem, cenario, unidade, id_grupo, posicao),
    FOREIGN KEY (origem, cenario, unidade, id_grupo) REFERENCES sim_grupo_email
) STRICT;
PRAGMA user_version = 77;
