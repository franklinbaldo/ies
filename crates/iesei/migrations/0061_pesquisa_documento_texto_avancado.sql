BEGIN;
ALTER TABLE pesquisa_documento_pagina_linha RENAME TO pesquisa_documento_pagina_linha_legado;
ALTER TABLE pesquisa_documento_pagina RENAME TO pesquisa_documento_pagina_legado;
ALTER TABLE pesquisa_documento_sem_resultado RENAME TO pesquisa_documento_sem_resultado_legado;
CREATE TABLE pesquisa_documento_sem_resultado (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    termo TEXT NOT NULL,
    q TEXT NOT NULL DEFAULT '',
    numero_proprio TEXT NOT NULL DEFAULT '',
    nome_na_arvore TEXT NOT NULL DEFAULT '',
    tipo_documental TEXT NOT NULL DEFAULT 'ambos' CHECK (tipo_documental IN ('ambos', 'gerados', 'externos')),
    descricao TEXT NOT NULL DEFAULT '',
    observacao TEXT NOT NULL DEFAULT '',
    PRIMARY KEY (origem, cenario, unidade, termo, q, numero_proprio, nome_na_arvore, tipo_documental, descricao, observacao)
) STRICT;
CREATE TABLE pesquisa_documento_pagina (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    termo TEXT NOT NULL,
    q TEXT NOT NULL DEFAULT '',
    numero_proprio TEXT NOT NULL DEFAULT '',
    nome_na_arvore TEXT NOT NULL DEFAULT '',
    tipo_documental TEXT NOT NULL DEFAULT 'ambos' CHECK (tipo_documental IN ('ambos', 'gerados', 'externos')),
    descricao TEXT NOT NULL DEFAULT '',
    observacao TEXT NOT NULL DEFAULT '',
    pagina INTEGER NOT NULL CHECK (pagina > 0),
    inicio INTEGER NOT NULL CHECK (inicio > 0),
    fim INTEGER NOT NULL CHECK (fim >= inicio),
    total INTEGER NOT NULL CHECK (total >= fim),
    PRIMARY KEY (origem, cenario, unidade, termo, q, numero_proprio, nome_na_arvore, tipo_documental, descricao, observacao, pagina),
    UNIQUE (origem, cenario, unidade, termo, q, numero_proprio, nome_na_arvore, tipo_documental, descricao, observacao, inicio)
) STRICT;
CREATE TABLE pesquisa_documento_pagina_linha (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    termo TEXT NOT NULL,
    q TEXT NOT NULL DEFAULT '',
    numero_proprio TEXT NOT NULL DEFAULT '',
    nome_na_arvore TEXT NOT NULL DEFAULT '',
    tipo_documental TEXT NOT NULL DEFAULT 'ambos' CHECK (tipo_documental IN ('ambos', 'gerados', 'externos')),
    descricao TEXT NOT NULL DEFAULT '',
    observacao TEXT NOT NULL DEFAULT '',
    pagina INTEGER NOT NULL,
    posicao INTEGER NOT NULL CHECK (posicao >= 0),
    id_documento TEXT NOT NULL,
    rotulo TEXT NOT NULL,
    unidade_linha TEXT,
    inclusao TEXT,
    id_anexo TEXT,
    PRIMARY KEY (origem, cenario, unidade, termo, q, numero_proprio, nome_na_arvore, tipo_documental, descricao, observacao, pagina, posicao),
    FOREIGN KEY (origem, cenario, unidade, termo, q, numero_proprio, nome_na_arvore, tipo_documental, descricao, observacao, pagina)
        REFERENCES pesquisa_documento_pagina(origem, cenario, unidade, termo, q, numero_proprio, nome_na_arvore, tipo_documental, descricao, observacao, pagina),
    FOREIGN KEY (origem, cenario, id_documento)
        REFERENCES documento_simulado(origem, cenario, id_documento)
) STRICT;
INSERT INTO pesquisa_documento_sem_resultado (origem, cenario, unidade, termo, q, numero_proprio, nome_na_arvore, tipo_documental) SELECT origem, cenario, unidade, termo, q, numero_proprio, nome_na_arvore, tipo_documental FROM pesquisa_documento_sem_resultado_legado;
INSERT INTO pesquisa_documento_pagina (origem, cenario, unidade, termo, q, numero_proprio, nome_na_arvore, tipo_documental, pagina, inicio, fim, total) SELECT origem, cenario, unidade, termo, q, numero_proprio, nome_na_arvore, tipo_documental, pagina, inicio, fim, total FROM pesquisa_documento_pagina_legado;
INSERT INTO pesquisa_documento_pagina_linha (origem, cenario, unidade, termo, q, numero_proprio, nome_na_arvore, tipo_documental, pagina, posicao, id_documento, rotulo, unidade_linha, inclusao, id_anexo) SELECT origem, cenario, unidade, termo, q, numero_proprio, nome_na_arvore, tipo_documental, pagina, posicao, id_documento, rotulo, unidade_linha, inclusao, id_anexo FROM pesquisa_documento_pagina_linha_legado;
DROP TABLE pesquisa_documento_pagina_linha_legado;
DROP TABLE pesquisa_documento_pagina_legado;
DROP TABLE pesquisa_documento_sem_resultado_legado;
PRAGMA user_version = 61;
COMMIT;
