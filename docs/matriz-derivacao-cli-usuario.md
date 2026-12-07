---
type: Guide
title: Consultas do usuário
description: Evidências das consultas da conta e da sessão do usuário
---

# Consultas do usuário

Parte da [matriz de capacidades](matriz-derivacao-cli.md).

## Pesquisas salvas do usuário

`ies usuario listar-pesquisas-salvas` abre o seletor a partir da
tela de pesquisa. O replay confirmou uma pesquisa salva na UnB e
na UFRJ e zero explícito em Goiás. A CLI usa três GETs. O teste
em bancada preserva zeros iniciais no ID. Ensaio em treinamento
`NOT_RUN`.
[PR #1102](https://github.com/franklinbaldo/ies/pull/1102) ·
[Replay da UnB, de Goiás e da UFRJ](https://github.com/franklinbaldo/ies/actions/runs/47843072039)

## Unidades permitidas ao usuário

`ies usuario listar-unidades` consulta a lista de unidades com
permissão e identifica a unidade ativa pela sigla e pelo ID publicado. A CLI usa dois GETs e
preserva a unidade da sessão. O replay confirmou o fluxo na UnB,
na UFRJ e em Goiás. Ensaio em treinamento `NOT_RUN`.
[PR #1106](https://github.com/franklinbaldo/ies/pull/1106) ·
[Replay da UnB, da UFRJ e de Goiás](https://github.com/franklinbaldo/ies/actions/runs/47846883513)

## Histórico de acessos do usuário

`ies usuario listar-acessos` segue o menu do Controle até o
histórico da sessão. O replay conferiu dez registros em Goiás
e na UnB. O teste com o binário real confirmou dois GETs com
dados sintéticos. Ensaio em treinamento `NOT_RUN`.
[PR #1113](https://github.com/franklinbaldo/ies/pull/1113) ·
[Replay de Goiás e da UnB](https://github.com/franklinbaldo/ies/actions/runs/47849156244)
