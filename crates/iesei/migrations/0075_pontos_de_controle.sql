CREATE TABLE processo_pontos_de_controle (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    id_procedimento TEXT NOT NULL,
    unidade TEXT NOT NULL,
    ponto_atual TEXT,
    historico_publicado INTEGER NOT NULL CHECK (historico_publicado IN (0, 1)),
    PRIMARY KEY (origem, cenario, id_procedimento, unidade),
    FOREIGN KEY (origem, cenario, id_procedimento)
        REFERENCES sim_processo(origem, cenario, id_procedimento)
) STRICT;

CREATE TABLE processo_pontos_de_controle_opcao (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    id_procedimento TEXT NOT NULL,
    unidade TEXT NOT NULL,
    posicao INTEGER NOT NULL CHECK (posicao >= 0),
    id_ponto TEXT NOT NULL,
    rotulo TEXT NOT NULL,
    PRIMARY KEY (origem, cenario, id_procedimento, unidade, posicao),
    UNIQUE (origem, cenario, id_procedimento, unidade, id_ponto),
    FOREIGN KEY (origem, cenario, id_procedimento, unidade)
        REFERENCES processo_pontos_de_controle(origem, cenario, id_procedimento, unidade)
        ON DELETE CASCADE
) STRICT;

CREATE TABLE processo_pontos_de_controle_historico (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    id_procedimento TEXT NOT NULL,
    unidade TEXT NOT NULL,
    posicao INTEGER NOT NULL CHECK (posicao >= 0),
    data_hora TEXT NOT NULL,
    usuario TEXT NOT NULL,
    rotulo TEXT NOT NULL,
    PRIMARY KEY (origem, cenario, id_procedimento, unidade, posicao),
    FOREIGN KEY (origem, cenario, id_procedimento, unidade)
        REFERENCES processo_pontos_de_controle(origem, cenario, id_procedimento, unidade)
        ON DELETE CASCADE
) STRICT;

PRAGMA user_version = 75;
