CREATE TABLE IF NOT EXISTS sim_documento_item (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    natureza TEXT NOT NULL CHECK(natureza IN ('I', 'E')),
    id_documento INTEGER NOT NULL,
    papel TEXT NOT NULL CHECK(papel IN ('interessado', 'destinatario', 'assunto')),
    posicao INTEGER NOT NULL,
    id_item TEXT NOT NULL,
    rotulo TEXT NOT NULL,
    PRIMARY KEY (origem, cenario, natureza, id_documento, papel, posicao)
);

CREATE TABLE IF NOT EXISTS sim_documento_remetente (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    natureza TEXT NOT NULL CHECK(natureza IN ('I', 'E')),
    id_documento INTEGER NOT NULL,
    id_remetente TEXT NOT NULL,
    rotulo TEXT NOT NULL,
    PRIMARY KEY (origem, cenario, natureza, id_documento)
);

PRAGMA user_version = 104;
