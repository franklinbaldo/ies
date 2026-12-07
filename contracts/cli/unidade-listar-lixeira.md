---
type: Contract
title: Listar a lixeira da unidade
description: Leitura dos itens de lixeira que o Controle publica para a unidade ativa
---

# Listar a lixeira da unidade

Use `ies unidade listar-lixeira` com uma sessão SEI configurada. Com
`--unidade`, a CLI exige que o Controle mostre a unidade pedida.

A CLI consulta o Controle e segue o link assinado de lixeira por GET.
Confere a unidade no link, no formulário e no rótulo da lista. A saída
mostra data, operação, processo, documento, identificação e unidade de
cada linha. Use `--json` para obter também o total e as requisições.

O perfil inicial atende à tabela de uma página observada no PEN3 e no
PEN4, com 8 e 6 itens. A CLI exige que a legenda, o total do formulário e
a quantidade de linhas concordem.

[Replay das duas gravações](../../src/unidade_lixeira/acervo.rs)
