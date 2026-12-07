BEGIN;
ALTER TABLE pesquisa_avancada_documental_linha RENAME TO pesquisa_avancada_documental_linha_legado;
ALTER TABLE pesquisa_avancada_documental_pagina RENAME TO pesquisa_avancada_documental_pagina_legado;
ALTER TABLE pesquisa_avancada_documental_zero RENAME TO pesquisa_avancada_documental_zero_legado;
CREATE TABLE pesquisa_avancada_documental_zero (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    orgaos TEXT NOT NULL,
    restringe INTEGER NOT NULL CHECK (restringe IN (0, 1)),
    q TEXT NOT NULL,
    data_inicio TEXT NOT NULL CHECK (length(data_inicio) > 0),
    data_fim TEXT NOT NULL CHECK (length(data_fim) > 0),
    descricao TEXT NOT NULL DEFAULT '',
    observacao TEXT NOT NULL DEFAULT '',
    PRIMARY KEY (origem, cenario, unidade, orgaos, restringe, q, data_inicio, data_fim, descricao, observacao)
) STRICT;
CREATE TABLE pesquisa_avancada_documental_pagina (
    chave INTEGER PRIMARY KEY,
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    orgaos TEXT NOT NULL,
    restringe INTEGER NOT NULL CHECK (restringe IN (0, 1)),
    q TEXT NOT NULL,
    data_inicio TEXT NOT NULL CHECK (length(data_inicio) > 0),
    data_fim TEXT NOT NULL CHECK (length(data_fim) > 0),
    descricao TEXT NOT NULL DEFAULT '',
    observacao TEXT NOT NULL DEFAULT '',
    pagina INTEGER NOT NULL CHECK (pagina > 0),
    inicio INTEGER NOT NULL CHECK (inicio > 0),
    fim INTEGER NOT NULL CHECK (fim >= inicio),
    total INTEGER NOT NULL CHECK (total >= fim),
    UNIQUE (origem, cenario, unidade, orgaos, restringe, q, data_inicio, data_fim, descricao, observacao, pagina),
    UNIQUE (origem, cenario, unidade, orgaos, restringe, q, data_inicio, data_fim, descricao, observacao, inicio)
) STRICT;
CREATE TABLE pesquisa_avancada_documental_linha (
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
INSERT INTO pesquisa_avancada_documental_zero
    (origem, cenario, unidade, orgaos, restringe, q, data_inicio, data_fim, descricao, observacao)
    SELECT origem, cenario, unidade, orgaos, restringe, q, data_inicio, data_fim, descricao, observacao FROM pesquisa_avancada_documental_zero_legado;
INSERT INTO pesquisa_avancada_documental_pagina
    (chave, origem, cenario, unidade, orgaos, restringe, q, data_inicio, data_fim, descricao, observacao, pagina, inicio, fim, total)
    SELECT chave, origem, cenario, unidade, orgaos, restringe, q, data_inicio, data_fim, descricao, observacao, pagina, inicio, fim, total
    FROM pesquisa_avancada_documental_pagina_legado;
INSERT INTO pesquisa_avancada_documental_linha
    SELECT chave, posicao, id_documento, rotulo, unidade_linha, data_documento, id_anexo FROM pesquisa_avancada_documental_linha_legado;
DROP TABLE pesquisa_avancada_documental_linha_legado;
DROP TABLE pesquisa_avancada_documental_pagina_legado;
DROP TABLE pesquisa_avancada_documental_zero_legado;
PRAGMA user_version = 70;
COMMIT;
