-- Reserve identities removed from a receiving scenario for synthetic allocation.
-- A reservation does not forbid observing the same received block again.
CREATE TABLE sim_bloco_numero_retirado (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    tipo TEXT NOT NULL CHECK(tipo='assinatura'),
    numero TEXT NOT NULL,
    PRIMARY KEY(origem,cenario,tipo,numero)
) STRICT;
-- Explicit synthetic mapping: no inference from labels or numeric coercion.
CREATE TABLE sim_bloco_vinculo_sintetico (
    origem TEXT NOT NULL CHECK(origem='https://sei.test/sei'),
    gerador TEXT NOT NULL,
    receptor TEXT NOT NULL CHECK(receptor<>gerador),
    tipo TEXT NOT NULL CHECK(tipo='assinatura'),
    numero TEXT NOT NULL,
    destino TEXT NOT NULL,
    retornado INTEGER NOT NULL DEFAULT 0 CHECK(retornado IN (0,1)),
    PRIMARY KEY(origem,gerador,tipo,numero,destino),
    UNIQUE(origem,receptor,tipo,numero),
    FOREIGN KEY(origem,gerador,tipo,numero,destino)
        REFERENCES sim_bloco_destino_sintetico(origem,cenario,tipo,numero,id),
    FOREIGN KEY(origem,receptor) REFERENCES controle_resumido(origem,cenario)
) STRICT;
PRAGMA user_version = 50;
