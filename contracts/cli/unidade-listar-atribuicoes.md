---
type: Contract
title: Listar processos atribuídos na unidade
description: Consulta de processos atribuídos via Controle (`procedimento_atribuicao_listar`)
operation: unidade.listar_atribuicoes
command: ies unidade listar-atribuicoes [--usuario USUARIO] [--pagina N | --todas]
effect: read-only
---

# Listar processos atribuídos na unidade

Execute `ies unidade listar-atribuicoes [--usuario USUARIO] [--pagina N | --todas]`
para consultar os processos atribuídos na unidade ativa por meio dos links
assinados `procedimento_atribuicao_listar` publicados no Controle (`procedimento_controlar`).

- Sem `--usuario`: abre o Controle (ou reutiliza a tela do login quando a sessão
  expira), identifica os usuários com atribuições exibidas na página e lê a
  página 1 de cada usuário (`1` GET se nenhum usuário estiver atribuído nesta página,
  ou `1 + K` GETs para `K` usuários distintos).
- Com `--usuario USUARIO`: aceita `id_usuario_atribuicao`, sigla/login ou nome
  exato do usuário e lê a lista `tblAtribuicoes` do usuário em `2` GETs (ou `1` GET
  após reutilização do Controle do login). Quando a tabela publica paginação
  Infra, `--pagina N` navega para a página pedida (`+1` POST) e `--todas` coleta
  todas as páginas em sequência contínua, exigindo unicidade de IDs e restaurando
  a página 1 ao final.
- A saída `--json` inclui `unidade`, `origem`, `requisicoes`, `total_declarado`,
  `total_observado`, `usuario` (com `--usuario`) ou `usuarios` (sem `--usuario`),
  `faixa_observada` (quando aplicável) e `atribuicoes` (`id`, `numero`, `tipo`,
  `usuario_id`, `usuario_sigla`, `usuario_nome`).
