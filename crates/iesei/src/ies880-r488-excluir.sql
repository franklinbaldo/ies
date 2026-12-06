-- Exclusão definitiva apenas no cadastro sintético, sem reciclar identidade.
DELETE FROM marcador_cadastro_item
WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id=?4
  AND ativo=?5 AND nome=?6
  AND EXISTS (SELECT 1 FROM controle_resumido
              WHERE origem=?1 AND cenario=?2 AND unidade=?3)
RETURNING id;
