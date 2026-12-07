-- Coortes documentais sintéticas com contato ativo (#879), independentes de P e D sem contato.
BEGIN;
CREATE TABLE pesquisa_documento_contato_sem_resultado (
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
    id_contato TEXT NOT NULL CHECK (length(trim(id_contato)) > 0),
    papel TEXT NOT NULL CHECK (papel IN ('interessado', 'remetente', 'destinatario', 'interessado,remetente', 'interessado,destinatario', 'remetente,destinatario', 'interessado,remetente,destinatario')),
    PRIMARY KEY (origem, cenario, unidade, termo, q, numero_proprio, nome_na_arvore, tipo_documental, descricao, observacao, id_contato, papel)
) STRICT;
CREATE TABLE pesquisa_documento_contato_pagina (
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
    id_contato TEXT NOT NULL CHECK (length(trim(id_contato)) > 0),
    papel TEXT NOT NULL CHECK (papel IN ('interessado', 'remetente', 'destinatario', 'interessado,remetente', 'interessado,destinatario', 'remetente,destinatario', 'interessado,remetente,destinatario')),
    pagina INTEGER NOT NULL CHECK (pagina > 0),
    inicio INTEGER NOT NULL CHECK (inicio > 0),
    fim INTEGER NOT NULL CHECK (fim >= inicio),
    total INTEGER NOT NULL CHECK (total >= fim),
    PRIMARY KEY (origem, cenario, unidade, termo, q, numero_proprio, nome_na_arvore, tipo_documental, descricao, observacao, id_contato, papel, pagina),
    UNIQUE (origem, cenario, unidade, termo, q, numero_proprio, nome_na_arvore, tipo_documental, descricao, observacao, id_contato, papel, inicio)
) STRICT;
CREATE TABLE pesquisa_documento_contato_pagina_linha (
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
    id_contato TEXT NOT NULL CHECK (length(trim(id_contato)) > 0),
    papel TEXT NOT NULL CHECK (papel IN ('interessado', 'remetente', 'destinatario', 'interessado,remetente', 'interessado,destinatario', 'remetente,destinatario', 'interessado,remetente,destinatario')),
    pagina INTEGER NOT NULL,
    posicao INTEGER NOT NULL CHECK (posicao >= 0),
    id_documento TEXT NOT NULL,
    rotulo TEXT NOT NULL,
    unidade_linha TEXT,
    inclusao TEXT,
    id_anexo TEXT,
    PRIMARY KEY (origem, cenario, unidade, termo, q, numero_proprio, nome_na_arvore, tipo_documental, descricao, observacao, id_contato, papel, pagina, posicao),
    FOREIGN KEY (origem, cenario, unidade, termo, q, numero_proprio, nome_na_arvore, tipo_documental, descricao, observacao, id_contato, papel, pagina)
        REFERENCES pesquisa_documento_contato_pagina(origem, cenario, unidade, termo, q, numero_proprio, nome_na_arvore, tipo_documental, descricao, observacao, id_contato, papel, pagina),
    FOREIGN KEY (origem, cenario, id_documento)
        REFERENCES documento_simulado(origem, cenario, id_documento)
) STRICT;
PRAGMA user_version = 72;
COMMIT;
