-- Candidato sintético: atualização condicional de um marcador ativo existente.
-- Parâmetros: origem, cenário, unidade, ID, nome antigo, código antigo,
-- descrição antiga, nome novo, chave nova (Rust lowercase), código novo, descrição nova.
UPDATE marcador_cadastro_item AS m
SET nome=?8, chave_nome=?9, codigo=?10, descricao=?11
WHERE m.origem=?1 AND m.cenario=?2 AND m.unidade=?3 AND m.id=?4 AND m.ativo=1
  AND m.nome=?5 AND m.codigo=?6 AND m.descricao=?7
  AND (m.nome<>?8 OR m.codigo<>?10 OR m.descricao<>?11)
  AND EXISTS (SELECT 1 FROM controle_resumido
              WHERE origem=?1 AND cenario=?2 AND unidade=?3)
  AND EXISTS (SELECT 1 FROM marcador_cadastro_cor WHERE codigo=?10)
  AND NOT EXISTS (SELECT 1 FROM marcador_cadastro_item AS outro
                  WHERE outro.origem=?1 AND outro.cenario=?2 AND outro.unidade=?3
                    AND outro.ativo=1 AND outro.id<>?4 AND outro.chave_nome=?9)
RETURNING id;
