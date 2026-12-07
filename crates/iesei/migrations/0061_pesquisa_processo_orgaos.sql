-- Coortes processuais por conjunto de órgãos (#874).
BEGIN;
ALTER TABLE pesquisa_processo_pagina_linha RENAME TO pesquisa_processo_pagina_linha_anterior;
ALTER TABLE pesquisa_processo_pagina RENAME TO pesquisa_processo_pagina_anterior;
CREATE TABLE pesquisa_processo_pagina (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    id_tipo TEXT NOT NULL,
    data_inicio TEXT NOT NULL,
    data_fim TEXT NOT NULL,
    id_contato TEXT NOT NULL,
    papel TEXT NOT NULL,
    descricao TEXT NOT NULL,
    observacao TEXT NOT NULL,
    orgaos TEXT NOT NULL DEFAULT '["0"]' CHECK (CASE WHEN json_valid(orgaos) THEN json_type(orgaos) = 'array' AND json_array_length(orgaos) > 0 ELSE 0 END),
    pagina INTEGER NOT NULL CHECK (pagina >= 1),
    inicio INTEGER NOT NULL CHECK (inicio >= 1),
    fim INTEGER NOT NULL,
    total INTEGER NOT NULL,
    CHECK ((id_contato = '' AND papel = '') OR (id_contato <> '' AND papel = 'interessado')),
    CHECK ((total = 0 AND pagina = 1 AND inicio = 1 AND fim = 0)
           OR (total >= fim AND fim >= inicio)),
    PRIMARY KEY (origem, cenario, unidade, id_tipo, data_inicio, data_fim, id_contato, papel, descricao, observacao, orgaos, pagina),
    UNIQUE (origem, cenario, unidade, id_tipo, data_inicio, data_fim, id_contato, papel, descricao, observacao, orgaos, inicio)
) STRICT;

CREATE TABLE pesquisa_processo_pagina_linha (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    id_tipo TEXT NOT NULL,
    data_inicio TEXT NOT NULL,
    data_fim TEXT NOT NULL,
    id_contato TEXT NOT NULL,
    papel TEXT NOT NULL,
    descricao TEXT NOT NULL,
    observacao TEXT NOT NULL,
    orgaos TEXT NOT NULL DEFAULT '["0"]' CHECK (CASE WHEN json_valid(orgaos) THEN json_type(orgaos) = 'array' AND json_array_length(orgaos) > 0 ELSE 0 END),
    pagina INTEGER NOT NULL,
    posicao INTEGER NOT NULL CHECK (posicao >= 0),
    id_procedimento TEXT NOT NULL,
    PRIMARY KEY (origem, cenario, unidade, id_tipo, data_inicio, data_fim, id_contato, papel, descricao, observacao, orgaos, pagina, posicao),
    UNIQUE (origem, cenario, unidade, id_tipo, data_inicio, data_fim, id_contato, papel, descricao, observacao, orgaos, pagina, id_procedimento),
    FOREIGN KEY (origem, cenario, unidade, id_tipo, data_inicio, data_fim, id_contato, papel, descricao, observacao, orgaos, pagina)
      REFERENCES pesquisa_processo_pagina
) STRICT;
CREATE TABLE pesquisa_processo_orgao (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    id_orgao TEXT NOT NULL CHECK (id_orgao <> ''),
    nome TEXT NOT NULL CHECK (nome <> ''),
    posicao INTEGER NOT NULL CHECK (posicao >= 0),
    selecionado INTEGER NOT NULL CHECK (selecionado IN (0, 1)),
    PRIMARY KEY (origem, cenario, unidade, id_orgao),
    UNIQUE (origem, cenario, unidade, posicao)
) STRICT;
INSERT INTO pesquisa_processo_pagina (origem, cenario, unidade, id_tipo, data_inicio, data_fim, id_contato, papel, descricao, observacao, orgaos, pagina, inicio, fim, total)
SELECT origem, cenario, unidade, id_tipo, data_inicio, data_fim, id_contato, papel, descricao, observacao, '["0"]', pagina, inicio, fim, total FROM pesquisa_processo_pagina_anterior;
INSERT INTO pesquisa_processo_pagina_linha (origem, cenario, unidade, id_tipo, data_inicio, data_fim, id_contato, papel, descricao, observacao, orgaos, pagina, posicao, id_procedimento)
SELECT origem, cenario, unidade, id_tipo, data_inicio, data_fim, id_contato, papel, descricao, observacao, '["0"]', pagina, posicao, id_procedimento FROM pesquisa_processo_pagina_linha_anterior;
DROP TABLE pesquisa_processo_pagina_linha_anterior;
DROP TABLE pesquisa_processo_pagina_anterior;
COMMIT;

PRAGMA user_version = 61;
