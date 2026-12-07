-- Configuração explícita do ambiente sintético, independente do número do bloco.
CREATE TABLE sim_bloco_rota_sintetica (
    origem TEXT NOT NULL CHECK(origem='https://sei.test/sei'),
    gerador TEXT NOT NULL,
    destino TEXT NOT NULL CHECK(length(destino)>0),
    receptor TEXT NOT NULL CHECK(receptor<>gerador),
    PRIMARY KEY(origem,gerador,destino),
    FOREIGN KEY(origem,gerador) REFERENCES controle_resumido(origem,cenario),
    FOREIGN KEY(origem,receptor) REFERENCES controle_resumido(origem,cenario)
) STRICT;
PRAGMA user_version = 69;
