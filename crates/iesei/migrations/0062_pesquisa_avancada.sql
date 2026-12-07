-- Páginas e sugestões da pesquisa processual observadas por unidade ou assunto.
CREATE TABLE IF NOT EXISTS pesquisa_avancada_pagina (
    chave INTEGER PRIMARY KEY,
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    orgaos TEXT NOT NULL,
    unidade_geradora TEXT NOT NULL,
    assunto TEXT NOT NULL,
    data_inicio TEXT NOT NULL,
    data_fim TEXT NOT NULL,
    pagina INTEGER NOT NULL CHECK (pagina >= 1),
    inicio INTEGER NOT NULL CHECK (inicio >= 1),
    fim INTEGER NOT NULL,
    total INTEGER NOT NULL,
    CHECK (unidade_geradora <> '' OR assunto <> ''),
    CHECK ((total = 0 AND pagina = 1 AND inicio = 1 AND fim = 0)
           OR (total >= fim AND fim >= inicio)),
    UNIQUE (origem, cenario, unidade, orgaos, unidade_geradora, assunto, data_inicio, data_fim, inicio)
) STRICT;

CREATE TABLE IF NOT EXISTS pesquisa_avancada_linha (
    chave INTEGER NOT NULL REFERENCES pesquisa_avancada_pagina(chave) ON DELETE CASCADE,
    posicao INTEGER NOT NULL,
    id_procedimento TEXT NOT NULL,
    PRIMARY KEY (chave, posicao),
    UNIQUE (chave, id_procedimento)
) STRICT;

CREATE TABLE IF NOT EXISTS pesquisa_avancada_sugestao (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    campo TEXT NOT NULL CHECK (campo IN ('unidade', 'assunto')),
    orgaos_ajax TEXT NOT NULL,
    termo TEXT NOT NULL,
    posicao INTEGER NOT NULL,
    id TEXT NOT NULL,
    rotulo TEXT NOT NULL,
    PRIMARY KEY (origem, cenario, unidade, campo, orgaos_ajax, termo, posicao),
    UNIQUE (origem, cenario, unidade, campo, orgaos_ajax, termo, id)
) STRICT;

PRAGMA user_version = 62;
