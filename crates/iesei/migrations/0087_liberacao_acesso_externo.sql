CREATE TABLE sim_liberacao_acesso_externo (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    id_procedimento TEXT NOT NULL,
    unidade TEXT NOT NULL,
    remetente TEXT NOT NULL CHECK (remetente != ''),
    PRIMARY KEY (origem, cenario, id_procedimento, unidade),
    FOREIGN KEY (origem, cenario, id_procedimento, unidade)
        REFERENCES sim_processo_acesso_externo(origem, cenario, id_procedimento, unidade)
        ON DELETE CASCADE
) STRICT;

CREATE TABLE sim_liberacao_acesso_externo_contato (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    id_procedimento TEXT NOT NULL,
    unidade TEXT NOT NULL,
    id_contato TEXT NOT NULL CHECK (id_contato != '' AND id_contato NOT GLOB '*[^0-9]*'),
    nome TEXT NOT NULL CHECK (nome != ''),
    email TEXT NOT NULL,
    id_participante TEXT NOT NULL CHECK (id_participante NOT GLOB '*[^0-9]*'),
    id_usuario_externo TEXT NOT NULL CHECK (id_usuario_externo NOT GLOB '*[^0-9]*'),
    PRIMARY KEY (origem, cenario, id_procedimento, unidade, id_contato),
    FOREIGN KEY (origem, cenario, id_procedimento, unidade)
        REFERENCES sim_liberacao_acesso_externo(origem, cenario, id_procedimento, unidade)
        ON DELETE CASCADE
) STRICT;

PRAGMA user_version = 87;
