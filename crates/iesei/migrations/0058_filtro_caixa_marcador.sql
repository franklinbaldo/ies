-- Estado da bancada para o filtro de marcador da sessão. Ausência desabilita a projeção.
CREATE TABLE sim_filtro_caixa_marcador (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    unidade TEXT NOT NULL,
    id_marcador TEXT NOT NULL CHECK (id_marcador NOT GLOB '*[^0-9]*'),
    PRIMARY KEY (origem, cenario, unidade),
    FOREIGN KEY (origem, cenario) REFERENCES controle_resumido(origem, cenario)
) STRICT;
PRAGMA user_version = 58;
