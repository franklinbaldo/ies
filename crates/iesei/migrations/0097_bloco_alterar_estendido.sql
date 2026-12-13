-- Synthetic support for bloco_interno_alterar and bloco_reuniao_alterar.
CREATE TABLE sim_bloco_cadastro_tipado (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    tipo TEXT NOT NULL CHECK(tipo IN ('interno', 'reuniao')),
    numero TEXT NOT NULL,
    grupo TEXT NOT NULL CHECK(length(grupo) > 0),
    PRIMARY KEY(origem, cenario, tipo, numero),
    FOREIGN KEY(origem, cenario, tipo, numero)
        REFERENCES sim_bloco_detalhe(origem, cenario, tipo, numero)
) STRICT;

CREATE TABLE sim_bloco_destino_tipado (
    origem TEXT NOT NULL,
    cenario TEXT NOT NULL,
    tipo TEXT NOT NULL CHECK(tipo = 'reuniao'),
    numero TEXT NOT NULL,
    posicao INTEGER NOT NULL CHECK(posicao >= 0),
    id TEXT NOT NULL CHECK(length(id)>0 AND instr(id,'¥')=0 AND instr(id,'±')=0),
    nome TEXT NOT NULL CHECK(length(nome)>0 AND instr(nome,'¥')=0 AND instr(nome,'±')=0),
    PRIMARY KEY(origem, cenario, tipo, numero, posicao),
    UNIQUE(origem, cenario, tipo, numero, id),
    FOREIGN KEY(origem, cenario, tipo, numero)
        REFERENCES sim_bloco_cadastro_tipado(origem, cenario, tipo, numero)
) STRICT;

PRAGMA user_version = 97;
