---
type: Guide
title: Consultas da barra do processo
description: Evidências de leitura dos controles oferecidos na barra do processo
---

# Consultas da barra do processo

Parte da [matriz de capacidades](matriz-derivacao-cli.md).

## Pontos de controle do processo

`ies processo pontos-de-controle NUP` lê o ponto selecionado,
as opções e o histórico pela barra do processo. O replay da
UFRJ conferiu a seleção e o histórico após a remoção. As
gravações de seis outras instalações confirmam a ausência da
oferta nas unidades capturadas. A bancada confirmou a consulta
sem escrita e recusou uma oferta de outra unidade. Ensaio da
CLI em treinamento `NOT_RUN`.
[PR #1119](https://github.com/franklinbaldo/ies/pull/1119) ·
[Replay e teste de ausência por instalação](https://github.com/franklinbaldo/ies/actions/runs/47851307515)

## Acessos externos do processo

`ies processo acessos-externos NUP` segue a oferta publicada na
barra do processo. O replay de Goiás confirmou zero acessos,
um acesso vigente e o mesmo ID depois do cancelamento. A
bancada confirmou duas modalidades de lista e a recusa quando
a oferta pertence a outra unidade. Ensaio da CLI em treinamento
`NOT_RUN`.
[PR #1129](https://github.com/franklinbaldo/ies/pull/1129) ·
[Replay de Goiás](https://github.com/franklinbaldo/ies/actions/runs/47855408055)

## Cancelar acesso externo do processo

`ies processo cancelar-acesso-externo` abre o modal da linha solicitada. A confirmação envia o motivo e relê a lista para verificar o cancelamento do mesmo acesso e preservar as outras linhas. A gravação de Goiás preserva o modal, o retorno e a releitura. O corpo do POST original está ausente. O teste da CLI cobre a confirmação e a repetição sem novo POST no anti-IES. Ensaio da CLI em treinamento `NOT_RUN`.

[PR #1137](https://github.com/franklinbaldo/ies/pull/1137) · [Replay de Goiás](https://github.com/franklinbaldo/ies/actions/runs/47858393262) · [Suíte Rust](https://github.com/franklinbaldo/ies/actions/runs/47858395750)

## Alterar ponto de controle do processo

`ies processo ponto-de-controle` aceita a opção oferecida pelo SEI ou `--retirar`. A confirmação confere a âncora do mesmo processo no retorno, a seleção relida e a nova linha de histórico. O replay da UFRJ cobre seleção e retirada a partir dos formulários nativos, com os corpos originais dos POSTs ausentes. O teste da CLI confirma a prévia, a escrita, a repetição sem novo POST e a preservação do histórico no anti-IES. Ensaio da CLI em treinamento `NOT_RUN`.

[PR #1141](https://github.com/franklinbaldo/ies/pull/1141) · [Replay da UFRJ](https://github.com/franklinbaldo/ies/actions/runs/47861385007) · [Suíte Rust](https://github.com/franklinbaldo/ies/actions/runs/47861399950)
