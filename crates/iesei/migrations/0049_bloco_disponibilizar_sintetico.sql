-- Synthetic fixture only; no production or authenticated SEI wire.
CREATE TABLE sim_bloco_geradora_sintetica (
    origem TEXT NOT NULL CHECK(origem='https://sei.test/sei'),
    cenario TEXT NOT NULL CHECK(length(cenario)>0),
    tipo TEXT NOT NULL CHECK(tipo='assinatura'), numero TEXT NOT NULL,
    unidade TEXT NOT NULL CHECK(length(trim(unidade))>0 AND instr(unidade,char(0))=0),
    PRIMARY KEY(origem,cenario,tipo,numero),
    FOREIGN KEY(origem,cenario,tipo,numero)
        REFERENCES sim_bloco_cadastro_sintetico(origem,cenario,tipo,numero)
) STRICT;
CREATE VIEW sim_bloco_disponivel_sintetico AS
SELECT c.origem,c.cenario,c.tipo,c.numero,g.unidade
FROM sim_bloco_cadastro_completo_sintetico c
JOIN sim_bloco_geradora_sintetica g USING(origem,cenario,tipo,numero)
JOIN controle_resumido r ON (r.origem,r.cenario,r.unidade)=(g.origem,g.cenario,g.unidade)
JOIN sim_bloco_detalhe d USING(origem,cenario,tipo,numero)
WHERE c.origem='https://sei.test/sei' AND c.tipo='assinatura'
AND c.estado='Gerado' AND d.total>0
AND EXISTS (SELECT 1 FROM sim_bloco_destino_sintetico t
    WHERE (t.origem,t.cenario,t.tipo,t.numero)=(c.origem,c.cenario,c.tipo,c.numero));

PRAGMA user_version = 49;
