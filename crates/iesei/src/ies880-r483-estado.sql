-- Hipótese sintética: troca de estado sem excluir ou recriar a identidade.
UPDATE marcador_cadastro_item AS m
SET ativo=?5
WHERE m.origem=?1 AND m.cenario=?2 AND m.unidade=?3 AND m.id=?4
  AND m.ativo<>?5
  AND EXISTS (SELECT 1 FROM controle_resumido
              WHERE origem=?1 AND cenario=?2 AND unidade=?3)
  AND (?5=0 OR NOT EXISTS (
       SELECT 1 FROM marcador_cadastro_item AS outro
       WHERE outro.origem=?1 AND outro.cenario=?2 AND outro.unidade=?3
         AND outro.ativo=1 AND outro.id<>?4 AND outro.chave_nome=m.chave_nome))
RETURNING id;
