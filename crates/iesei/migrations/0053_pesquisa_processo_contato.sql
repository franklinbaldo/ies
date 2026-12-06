-- Coortes sintéticas de pesquisa processual por interessado (#874).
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
    pagina INTEGER NOT NULL CHECK (pagina >= 1),
    inicio INTEGER NOT NULL CHECK (inicio >= 1),
    fim INTEGER NOT NULL,
    total INTEGER NOT NULL,
    CHECK (id_tipo <> '' OR data_inicio <> '' OR data_fim <> '' OR id_contato <> ''),
    CHECK ((id_contato = '' AND papel = '') OR (id_contato <> '' AND papel = 'interessado')),
    CHECK ((total = 0 AND pagina = 1 AND inicio = 1 AND fim = 0)
           OR (total >= fim AND fim >= inicio)),
    PRIMARY KEY (origem, cenario, unidade, id_tipo, data_inicio, data_fim, id_contato, papel, pagina),
    UNIQUE (origem, cenario, unidade, id_tipo, data_inicio, data_fim, id_contato, papel, inicio)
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
    pagina INTEGER NOT NULL,
    posicao INTEGER NOT NULL CHECK (posicao >= 0),
    id_procedimento TEXT NOT NULL,
    PRIMARY KEY (origem, cenario, unidade, id_tipo, data_inicio, data_fim, id_contato, papel, pagina, posicao),
    UNIQUE (origem, cenario, unidade, id_tipo, data_inicio, data_fim, id_contato, papel, pagina, id_procedimento),
    FOREIGN KEY (origem, cenario, unidade, id_tipo, data_inicio, data_fim, id_contato, papel, pagina)
      REFERENCES pesquisa_processo_pagina
) STRICT;
INSERT INTO pesquisa_processo_pagina
    (origem, cenario, unidade, id_tipo, data_inicio, data_fim, id_contato, papel, pagina, inicio, fim, total)
SELECT origem, cenario, unidade, id_tipo, data_inicio, data_fim, '', '', pagina, inicio, fim, total
FROM pesquisa_processo_pagina_anterior;
INSERT INTO pesquisa_processo_pagina_linha
    (origem, cenario, unidade, id_tipo, data_inicio, data_fim, id_contato, papel, pagina, posicao, id_procedimento)
SELECT origem, cenario, unidade, id_tipo, data_inicio, data_fim, '', '', pagina, posicao, id_procedimento
FROM pesquisa_processo_pagina_linha_anterior;
DROP TABLE pesquisa_processo_pagina_linha_anterior;
DROP TABLE pesquisa_processo_pagina_anterior;
CREATE TABLE pesquisa_contato_consulta (
    origem TEXT NOT NULL, cenario TEXT NOT NULL, unidade TEXT NOT NULL,
    termo TEXT NOT NULL CHECK (length(trim(termo)) > 0),
    PRIMARY KEY (origem, cenario, unidade, termo)
) STRICT;
CREATE TABLE pesquisa_contato_item (
    origem TEXT NOT NULL, cenario TEXT NOT NULL, unidade TEXT NOT NULL, termo TEXT NOT NULL,
    posicao INTEGER NOT NULL CHECK (posicao >= 0),
    id_contato TEXT NOT NULL CHECK (length(trim(id_contato)) > 0),
    rotulo TEXT NOT NULL CHECK (length(trim(rotulo)) > 0),
    PRIMARY KEY (origem, cenario, unidade, termo, posicao),
    UNIQUE (origem, cenario, unidade, termo, id_contato),
    FOREIGN KEY (origem, cenario, unidade, termo) REFERENCES pesquisa_contato_consulta
) STRICT;
COMMIT;
PRAGMA user_version = 53;
