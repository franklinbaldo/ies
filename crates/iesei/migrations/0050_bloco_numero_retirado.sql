-- Reserve identities removed from a receiving scenario for synthetic allocation.
-- A reservation does not forbid observing the same received block again.
CREATE TABLE sim_bloco_numero_retirado (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    tipo TEXT NOT NULL CHECK(tipo='assinatura'),
    numero TEXT NOT NULL,
    PRIMARY KEY(origem,cenario,tipo,numero)
) STRICT;
PRAGMA user_version = 50;
