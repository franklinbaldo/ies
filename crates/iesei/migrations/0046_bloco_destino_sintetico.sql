-- Private synthetic fixture proposal; apply after migrations 0028/0029.
-- Do not run on production or treat this as authenticated SEI wire.
CREATE TABLE sim_bloco_cadastro_sintetico (
    origem TEXT NOT NULL, cenario TEXT NOT NULL,
    tipo TEXT NOT NULL CHECK(tipo = 'assinatura'), numero TEXT NOT NULL,
    grupo TEXT NOT NULL CHECK(length(grupo) > 0),
    PRIMARY KEY(origem,cenario,tipo,numero),
    FOREIGN KEY(origem,cenario,tipo,numero)
        REFERENCES sim_bloco_detalhe(origem,cenario,tipo,numero)
) STRICT;
CREATE TABLE sim_bloco_destino_sintetico (
    origem TEXT NOT NULL, cenario TEXT NOT NULL, tipo TEXT NOT NULL, numero TEXT NOT NULL,
    posicao INTEGER NOT NULL CHECK(posicao >= 0),
    id TEXT NOT NULL CHECK(length(id)>0 AND instr(id,'¥')=0 AND instr(id,'±')=0),
    nome TEXT NOT NULL CHECK(length(nome)>0 AND instr(nome,'¥')=0 AND instr(nome,'±')=0),
    PRIMARY KEY(origem,cenario,tipo,numero,posicao),
    UNIQUE(origem,cenario,tipo,numero,id),
    FOREIGN KEY(origem,cenario,tipo,numero)
        REFERENCES sim_bloco_cadastro_sintetico(origem,cenario,tipo,numero)
) STRICT;
-- The existing list row is the only description source. Require complete
-- single-page list and detail; distinguish missing cadastro from empty destinations.
CREATE VIEW sim_bloco_cadastro_completo_sintetico AS
SELECT c.origem,c.cenario,c.tipo,c.numero,c.grupo,l.descricao,l.estado
FROM sim_bloco_cadastro_sintetico c
JOIN sim_bloco_detalhe d USING(origem,cenario,tipo,numero)
JOIN sim_bloco_linha l USING(origem,cenario,tipo,numero)
JOIN sim_bloco_pagina p USING(origem,cenario,tipo,pagina)
WHERE p.pagina=1 AND p.inicio=1 AND p.fim=p.total
AND (SELECT count(*) FROM sim_bloco_pagina q
     WHERE (q.origem,q.cenario,q.tipo)=(c.origem,c.cenario,c.tipo))=1
AND (SELECT count(*) FROM sim_bloco_linha q
     WHERE (q.origem,q.cenario,q.tipo,q.pagina)=(c.origem,c.cenario,c.tipo,1))=p.total
AND ((d.total=0 AND d.inicio IS NULL AND d.fim IS NULL)
     OR (d.total>0 AND d.inicio=1 AND d.fim=d.total))
AND (SELECT count(*) FROM sim_bloco_item i
     WHERE (i.origem,i.cenario,i.tipo,i.numero)=(c.origem,c.cenario,c.tipo,c.numero))=d.total;

PRAGMA user_version = 46;
