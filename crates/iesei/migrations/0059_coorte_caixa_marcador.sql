-- Coorte explícita da visão M da caixa sintética, independente de cadastro/associações.
CREATE TABLE sim_caixa_marcador_escopo (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    PRIMARY KEY (origem, cenario, unidade),
    FOREIGN KEY (origem, cenario, unidade)
        REFERENCES sim_filtro_caixa_marcador(origem, cenario, unidade)
) STRICT;
CREATE TABLE sim_caixa_marcador_item (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    id_marcador TEXT NOT NULL CHECK (id_marcador <> '' AND id_marcador NOT GLOB '*[^0-9]*'),
    nome TEXT NOT NULL CHECK (length(trim(nome)) > 0),
    ativo INTEGER NOT NULL CHECK (ativo IN (0,1)),
    PRIMARY KEY (origem, cenario, unidade, id_marcador),
    FOREIGN KEY (origem, cenario, unidade)
        REFERENCES sim_caixa_marcador_escopo(origem, cenario, unidade)
) STRICT;
CREATE TABLE sim_caixa_marcador_processo (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    id_marcador TEXT NOT NULL,
    categoria TEXT NOT NULL CHECK (categoria IN ('recebidos','gerados')),
    id_processo TEXT NOT NULL CHECK (id_processo <> ''),
    PRIMARY KEY (origem, cenario, unidade, id_marcador, categoria, id_processo),
    FOREIGN KEY (origem, cenario, unidade, id_marcador)
        REFERENCES sim_caixa_marcador_item(origem, cenario, unidade, id_marcador)
) STRICT;
PRAGMA user_version = 59;
