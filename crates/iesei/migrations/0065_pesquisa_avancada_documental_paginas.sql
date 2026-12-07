-- Páginas observadas de documentos gerados por órgão e data de geração.
CREATE TABLE IF NOT EXISTS pesquisa_avancada_documental_pagina (
    chave INTEGER PRIMARY KEY,
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    orgaos TEXT NOT NULL,
    restringe INTEGER NOT NULL CHECK (restringe IN (0, 1)),
    q TEXT NOT NULL CHECK (length(q) > 0),
    data_inicio TEXT NOT NULL CHECK (length(data_inicio) > 0),
    data_fim TEXT NOT NULL CHECK (length(data_fim) > 0),
    pagina INTEGER NOT NULL CHECK (pagina > 0),
    inicio INTEGER NOT NULL CHECK (inicio > 0),
    fim INTEGER NOT NULL CHECK (fim >= inicio),
    total INTEGER NOT NULL CHECK (total >= fim),
    UNIQUE (origem, cenario, unidade, orgaos, restringe, q, data_inicio, data_fim, pagina),
    UNIQUE (origem, cenario, unidade, orgaos, restringe, q, data_inicio, data_fim, inicio)
) STRICT;

CREATE TABLE IF NOT EXISTS pesquisa_avancada_documental_linha (
    chave INTEGER NOT NULL REFERENCES pesquisa_avancada_documental_pagina(chave) ON DELETE CASCADE,
    posicao INTEGER NOT NULL CHECK (posicao >= 0),
    id_documento TEXT NOT NULL,
    rotulo TEXT NOT NULL,
    unidade_linha TEXT,
    data_documento TEXT,
    id_anexo TEXT,
    PRIMARY KEY (chave, posicao),
    UNIQUE (chave, id_documento)
) STRICT;

PRAGMA user_version = 65;
