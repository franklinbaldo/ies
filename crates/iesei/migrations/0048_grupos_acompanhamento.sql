-- 0048: hipótese sintética mínima dos grupos oferecidos no cadastro de
-- Acompanhamento Especial, por unidade. A opção em branco ("null") do
-- select não é linha desta tabela: o anti-IES sempre a publica.
CREATE TABLE processo_acompanhamento_grupo (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    id_grupo TEXT NOT NULL CHECK (id_grupo <> '' AND id_grupo NOT GLOB '*[^0-9]*'),
    nome TEXT NOT NULL CHECK (nome <> ''),
    PRIMARY KEY (origem, cenario, unidade, id_grupo),
    UNIQUE (origem, cenario, unidade, nome)
) STRICT;
PRAGMA user_version = 48;
