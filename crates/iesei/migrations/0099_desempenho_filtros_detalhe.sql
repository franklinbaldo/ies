CREATE TABLE sim_desempenho_orgao (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    valor TEXT NOT NULL,
    sigla TEXT NOT NULL,
    posicao INTEGER NOT NULL,
    PRIMARY KEY (origem, cenario, unidade, valor)
) STRICT;

CREATE TABLE sim_desempenho_tipo_catalogo (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    id_tipo TEXT NOT NULL,
    descricao TEXT NOT NULL,
    PRIMARY KEY (origem, cenario, id_tipo)
) STRICT;

CREATE TABLE sim_desempenho_consulta (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    de TEXT NOT NULL,
    ate TEXT NOT NULL,
    concluidos INTEGER NOT NULL CHECK (concluidos IN (0, 1)),
    orgao TEXT NOT NULL,
    tipos_hdn TEXT NOT NULL,
    PRIMARY KEY (origem, cenario, unidade, de, ate, concluidos, orgao, tipos_hdn)
) STRICT;

CREATE TABLE sim_desempenho_consulta_item (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    de TEXT NOT NULL,
    ate TEXT NOT NULL,
    concluidos INTEGER NOT NULL,
    orgao TEXT NOT NULL,
    tipos_hdn TEXT NOT NULL,
    posicao INTEGER NOT NULL,
    tipo TEXT NOT NULL,
    quantidade INTEGER NOT NULL CHECK (quantidade >= 0),
    tempo_medio TEXT NOT NULL,
    id_estatisticas TEXT,
    id_tipo_procedimento TEXT,
    PRIMARY KEY (origem, cenario, unidade, de, ate, concluidos, orgao, tipos_hdn, posicao),
    FOREIGN KEY (origem, cenario, unidade, de, ate, concluidos, orgao, tipos_hdn)
        REFERENCES sim_desempenho_consulta(origem, cenario, unidade, de, ate, concluidos, orgao, tipos_hdn)
        ON DELETE CASCADE
) STRICT;

CREATE TABLE sim_desempenho_detalhe (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    id_estatisticas TEXT NOT NULL,
    id_tipo_procedimento TEXT NOT NULL,
    posicao INTEGER NOT NULL,
    processo TEXT NOT NULL,
    id_procedimento TEXT NOT NULL,
    abertura TEXT NOT NULL,
    conclusao TEXT NOT NULL,
    tempo TEXT NOT NULL,
    PRIMARY KEY (origem, cenario, id_estatisticas, id_tipo_procedimento, posicao)
) STRICT;

PRAGMA user_version = 99;
