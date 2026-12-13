---
type: Contract
title: Listar prazos da unidade
description: Consulta da página de Controles de Prazos publicada pelo SEI
---

# Listar prazos da unidade

Execute `ies unidade listar-prazos [--pagina N | --todas]` para ler a
página de Controles de Prazos da unidade ativa. Com índice vazio, a CLI
abre o Controle e segue o link assinado do menu em dois GETs. Com a
oferta guardada na mesma instalação, sessão e unidade, faz um GET. A
resposta precisa confirmar a sigla da unidade e o escopo do formulário.
Quando a oferta guardada falhar por expiração ou inconsistência, a CLI
volta pelo Controle.

Com `--pagina N`, o comando recusa páginas fora do intervalo calculável
antes de enviar qualquer POST e, quando oferecida, navega pelo paginador
Infra (`hdnInfraPaginaAtual`). Com `--todas`, percorre todas as páginas
em ordem, exige continuidade de faixa e unicidade de IDs e restaura a
página inicial da sessão.

A saída JSON traz `unidade`, `requisicoes`, `total_declarado`, `itens`,
`faixa_observada` (quando publicada) e `pagina_atual` (com `--pagina`).
Cada item inclui ID, número do processo como aparece na tela, usuário,
data programada e prazo restante publicado. Se a célula de conclusão
tiver data, o item inclui `data_conclusao`.

O comando lê a página observada e recusa tabela, colunas, datas ou
contagens incoerentes. O replay das gravações cobre as listas de Goiás
(37 registros) e da UnB (10 registros), com e sem data de conclusão.

Quando o formulário publicado traz área de resultados vazia, contador
zero e os campos de seleção vazios, a saída traz `total_declarado: 0`
e `itens: []`. [Observação no PEN3](../../docs/validacao-live/2026-12-09-pen3-lista-prazos-vazia.md)

[Evidências por instalação](../evidencias/unidade-listar_prazos.md)
· [Paginação Infra](../../src/paginacao_infra.rs)
· [Validação ao vivo (13/12/2026)](../../docs/validacao-live/2026-12-13-avanco-prazos-lixeira-e-capacidades-prod.md)
