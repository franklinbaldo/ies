---
type: Contract
title: Listar a lixeira da unidade
description: Leitura dos itens de lixeira que o Controle publica para a unidade ativa
---

# Listar a lixeira da unidade

Use `ies unidade listar-lixeira [--pagina N | --todas]` com uma sessão
SEI configurada. Com `--unidade`, a CLI exige que a lista mostre a
unidade pedida.

A CLI segue o link assinado da lixeira em um GET quando o Controle já
o guardou para a instalação, sessão e unidade. Sem a oferta guardada,
lê o Controle e abre a lista em dois GETs. Confere a unidade no link,
no formulário e no rótulo da lista. A saída mostra data, operação,
processo, documento, identificação e unidade de cada linha. Use
`--json` para obter também `total`, `total_declarado`, `faixa_observada`
(quando paginada), `pagina_atual` (com `--pagina`) e `requisicoes`.

A leitura aceita tabelas de página única ou paginadas via `ler_legenda`
(`N registros - I a F`), conferindo `hdnInfraNroItens`, a legenda e a
quantidade de linhas. A forma vazia observada no PEN3 tem total zero no
campo do formulário e a área da tabela vazia. Com `--pagina N`, navega
pelo paginador Infra após validar o intervalo calculável antes de enviar
POST; com `--todas`, lê todas as páginas em ordem contínua e restaura a
página inicial da sessão.

[Replay das duas gravações](../../src/unidade_lixeira/acervo.rs)
· [Paginação Infra](../../src/paginacao_infra.rs)
· [Ensaio de reuso no PEN3](../../docs/validacao-live/2026-12-09-pen3-reuso-listas-unidade.md)
· [Validação ao vivo (13/12/2026)](../../docs/validacao-live/2026-12-13-avanco-prazos-lixeira-e-capacidades-prod.md)
