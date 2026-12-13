---
type: Contract
title: Listar favoritos da unidade
description: Consulta das páginas de Favoritos (`protocolo_modelo_listar`) publicadas pelo SEI
operation: unidade.listar_favoritos
command: ies unidade listar-favoritos [--pagina N | --todas]
effect: read-only
---

# Listar favoritos da unidade

Execute `ies unidade listar-favoritos [--pagina N | --todas]` para consultar a
tela `protocolo_modelo_listar` da unidade ativa. Sem índice, a CLI abre o
Controle e segue o link assinado do menu em 2 GETs; com a oferta guardada e
válida no índice local para a mesma instalação, sessão e unidade, lê em 1 GET.

Com `--pagina N`, navega para a página 1-based informada pelo paginador Infra;
com `--todas`, lê todas as páginas em ordem contínua, exige continuidade de
faixa e unicidade de IDs e restaura a página inicial da sessão.

A saída `--json` inclui `unidade`, `requisicoes`, `total_declarado`,
`faixa_observada` (quando publicada), `pagina_atual` (com `--pagina`) e
`itens` (`id`, `protocolo`, `tipo`, `usuario`, `data`, `descricao`, `grupo`).
Tabela vazia com `Nenhum registro encontrado.` e `hdnInfraNroItens=0` retorna
`total_declarado: 0` e `itens: []`.
