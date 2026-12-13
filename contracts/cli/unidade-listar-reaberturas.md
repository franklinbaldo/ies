---
type: Contract
title: Listar reaberturas programadas da unidade
description: Consulta das reaberturas programadas (agendadas ou efetivadas) publicadas pelo SEI
operation: unidade.listar_reaberturas
command: ies unidade listar-reaberturas [--pagina N | --todas] [--efetivadas]
effect: read-only
---

# Listar reaberturas programadas da unidade

Execute `ies unidade listar-reaberturas [--pagina N | --todas] [--efetivadas]`
para consultar `reabertura_programada_listar` na unidade ativa. Sem índice,
a CLI abre o Controle e segue o link assinado do menu em 2 GETs; com a oferta
guardada e válida no índice local para a mesma instalação, sessão e unidade,
lê diretamente em 1 GET.

Com `--efetivadas`, caso a página inicial servida esteja em agendadas
(`hdnSinAgendadas=S`), envia um POST preservando os critérios do formulário
para alternar `hdnSinAgendadas=N`. Com `--pagina N`, navega para a página
1-based informada; com `--todas`, lê todas as páginas em ordem contínua e
restaura a página inicial.

A saída `--json` inclui `unidade`, `efetivadas`, `requisicoes`,
`total_declarado`, `faixa_observada` (quando publicada), `pagina_atual`
(com `--pagina`) e `itens` (`id`, `processo`, `tipo`, `data_programada`,
`usuario`). Em bancada sintética (`tests/aies_reaberturas_cli.rs`) e ao vivo
nas instalações alcançáveis de treinamento (`pen1`–`pen4`, `ufrj`, `go`),
tabela vazia com `Nenhum registro encontrado.` e `hdnInfraNroItens=0` resulta
em `total_declarado: 0` e `itens: []`.
