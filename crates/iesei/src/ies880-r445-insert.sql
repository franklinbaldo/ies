INSERT INTO marcador_cadastro_item
(origem, cenario, unidade, nome, chave_nome, codigo, descricao, ativo)
SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7, 1
WHERE EXISTS (SELECT 1 FROM marcador_cadastro_escopo
              WHERE origem=?1 AND cenario=?2 AND unidade=?3)
  AND EXISTS (SELECT 1 FROM marcador_cadastro_cor WHERE codigo=?6)
  AND EXISTS (SELECT 1 FROM controle_resumido
              WHERE origem=?1 AND cenario=?2 AND unidade=?3)
ON CONFLICT (origem, cenario, unidade, chave_nome) WHERE ativo=1 DO NOTHING
RETURNING id
