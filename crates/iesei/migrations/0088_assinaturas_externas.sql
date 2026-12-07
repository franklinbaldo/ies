CREATE TABLE sim_assinatura_externa_oferta (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    processo TEXT NOT NULL,
    documento TEXT NOT NULL,
    unidade TEXT NOT NULL,
    remetente TEXT NOT NULL CHECK (remetente != ''),
    PRIMARY KEY (origem, cenario, processo, documento, unidade)
) STRICT;

CREATE TABLE sim_assinatura_externa_usuario (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    processo TEXT NOT NULL,
    documento TEXT NOT NULL,
    unidade TEXT NOT NULL,
    id_usuario TEXT NOT NULL CHECK (id_usuario != '' AND id_usuario NOT GLOB '*[^0-9]*'),
    nome TEXT NOT NULL CHECK (nome != ''),
    email TEXT NOT NULL CHECK (email != ''),
    PRIMARY KEY (origem, cenario, processo, documento, unidade, id_usuario),
    FOREIGN KEY (origem, cenario, processo, documento, unidade)
        REFERENCES sim_assinatura_externa_oferta(origem, cenario, processo, documento, unidade)
        ON DELETE CASCADE
) STRICT;

CREATE TABLE sim_assinatura_externa_liberacao (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    processo TEXT NOT NULL,
    documento TEXT NOT NULL,
    unidade TEXT NOT NULL,
    usuario TEXT NOT NULL,
    liberacao TEXT NOT NULL,
    validade TEXT NOT NULL,
    visualizacao TEXT NOT NULL DEFAULT '',
    utilizacao TEXT NOT NULL DEFAULT '',
    cancelamento TEXT NOT NULL DEFAULT '',
    FOREIGN KEY (origem, cenario, processo, documento, unidade)
        REFERENCES sim_assinatura_externa_oferta(origem, cenario, processo, documento, unidade)
        ON DELETE CASCADE
) STRICT;

CREATE INDEX sim_assinatura_externa_liberacao_escopo
    ON sim_assinatura_externa_liberacao(origem, cenario, processo, documento, unidade);

PRAGMA user_version = 88;
