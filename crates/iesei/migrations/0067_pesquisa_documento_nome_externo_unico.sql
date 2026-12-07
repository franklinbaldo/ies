-- Resultado HTTP 302 observado ao buscar documentos externos por nome na árvore.
CREATE TABLE IF NOT EXISTS pesquisa_documento_nome_externo_unico (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    nome_na_arvore TEXT NOT NULL CHECK (nome_na_arvore <> ''),
    id_documento TEXT NOT NULL CHECK (id_documento <> '' AND id_documento NOT GLOB '*[^0-9]*'),
    id_procedimento TEXT NOT NULL CHECK (id_procedimento <> '' AND id_procedimento NOT GLOB '*[^0-9]*'),
    PRIMARY KEY (origem, cenario, unidade, nome_na_arvore)
) STRICT;

PRAGMA user_version = 67;
