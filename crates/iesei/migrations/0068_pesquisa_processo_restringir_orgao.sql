-- A caixa de restrição por órgão é um critério distinto do seletor de órgãos.
BEGIN;
ALTER TABLE pesquisa_avancada_linha RENAME TO pesquisa_avancada_linha_anterior;
ALTER TABLE pesquisa_avancada_pagina RENAME TO pesquisa_avancada_pagina_anterior;

CREATE TABLE pesquisa_avancada_pagina (
    chave INTEGER PRIMARY KEY,
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    orgaos TEXT NOT NULL,
    unidade_geradora TEXT NOT NULL,
    assunto TEXT NOT NULL,
    data_inicio TEXT NOT NULL,
    data_fim TEXT NOT NULL,
    restringe_orgao INTEGER NOT NULL CHECK (restringe_orgao IN (0, 1)),
    pagina INTEGER NOT NULL CHECK (pagina >= 1),
    inicio INTEGER NOT NULL CHECK (inicio >= 1),
    fim INTEGER NOT NULL,
    total INTEGER NOT NULL,
    CHECK ((restringe_orgao = 0 AND (unidade_geradora <> '' OR assunto <> ''))
           OR (restringe_orgao = 1 AND unidade_geradora = '' AND assunto = ''
               AND data_inicio <> '' AND data_fim <> '')),
    CHECK ((total = 0 AND pagina = 1 AND inicio = 1 AND fim = 0)
           OR (total >= fim AND fim >= inicio)),
    UNIQUE (origem, cenario, unidade, orgaos, unidade_geradora, assunto,
            data_inicio, data_fim, restringe_orgao, inicio)
) STRICT;

CREATE TABLE pesquisa_avancada_linha (
    chave INTEGER NOT NULL REFERENCES pesquisa_avancada_pagina(chave) ON DELETE CASCADE,
    posicao INTEGER NOT NULL,
    id_procedimento TEXT NOT NULL,
    PRIMARY KEY (chave, posicao),
    UNIQUE (chave, id_procedimento)
) STRICT;

INSERT INTO pesquisa_avancada_pagina
    (chave, origem, cenario, unidade, orgaos, unidade_geradora, assunto,
     data_inicio, data_fim, restringe_orgao, pagina, inicio, fim, total)
SELECT chave, origem, cenario, unidade, orgaos, unidade_geradora, assunto,
       data_inicio, data_fim, 0, pagina, inicio, fim, total
FROM pesquisa_avancada_pagina_anterior;

INSERT INTO pesquisa_avancada_linha (chave, posicao, id_procedimento)
SELECT chave, posicao, id_procedimento FROM pesquisa_avancada_linha_anterior;

DROP TABLE pesquisa_avancada_linha_anterior;
DROP TABLE pesquisa_avancada_pagina_anterior;
COMMIT;

PRAGMA user_version = 68;
