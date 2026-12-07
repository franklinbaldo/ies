---
type: CommandContract
title: ies usuario listar-unidades
description: Leitura da lista de unidades com permissão na sessão ativa
---

# ies usuario listar-unidades

A CLI lê o Controle e abre a tela **Trocar Unidade** pelo link que
o Controle publica. São dois GETs. A unidade marcada na lista deve
coincidir com a unidade exibida no Controle. Filtros ativos e
listas incompletas geram erro.

Com `--json`, a CLI retorna a unidade `ativa`, a lista `unidades`
na ordem publicada e o número de `requisicoes`. Cada unidade conserva
`id_unidade`, `sigla` e `descricao`. Nenhum formulário de troca é
enviado. A unidade ativa da sessão continua a mesma.

## Evidência

O replay confronta a oferta do Controle e o HTML original da lista
na UnB, na UFRJ e em Goiás. O teste da CLI usa duas respostas
sintéticas por TLS local. Ensaio da CLI em treinamento `NOT_RUN`.
[Índice de gravações](../evidencias/usuario-listar_unidades.md)
