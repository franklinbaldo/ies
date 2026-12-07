---
type: Guide
title: Painéis e relatórios da unidade
description: Evidências dos painéis e relatórios publicados pelo SEI
---

# Painéis e relatórios da unidade

Parte da [matriz de capacidades](matriz-derivacao-cli.md).

## Painel de Controle

`ies unidade painel` abre o painel oferecido na tela Controle e lê os
quadros da unidade na ordem publicada. Preserva avisos, células vazias
e quantidades, inclusive quando a instalação oferece quadros adicionais.

O replay passou em Goiás, UnB, UFRJ e PEN1 a PEN4. A bancada confere
a unidade, os quadros e a ausência da oferta quando falta uma
observação daquele cenário. Ensaio da CLI em treinamento `NOT_RUN`.
[Contrato](../contracts/cli/unidade-painel.md) ·
[PR #1160](https://github.com/franklinbaldo/ies/pull/1160) ·
[Replay](https://github.com/franklinbaldo/ies/actions/runs/47877550142) ·
[CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47877567367)

## Desempenho dos processos da unidade

`ies unidade desempenho --de DATA --ate DATA [--concluidos]` abre o
relatório pela opção do Controle. A CLI confere o período e o modo
devolvidos e publica os resultados associados à unidade da sessão.

O replay conferiu os modos registrados em Goiás, UnB e PEN1. O teste
com o anti-IES verificou as duas saídas, a ausência de observação do
período e a recusa de respostas com critérios divergentes. A bancada
usa a observação do período naquela unidade. Ensaio da CLI em
treinamento `NOT_RUN`.
[Contrato](../contracts/cli/unidade-desempenho.md) ·
[PR #1162](https://github.com/franklinbaldo/ies/pull/1162) ·
[Replay](https://github.com/franklinbaldo/ies/actions/runs/47887045855) ·
[CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47887058106)

## Consultar estatísticas agregadas da unidade

`ies unidade estatisticas --de DATA --ate DATA` deriva o POST do
formulário e confere o período devolvido. A resposta traz os totais
publicados pelo SEI e preserva como ausentes os indicadores que a
instalação omite. A bancada confirma a leitura dos agregados em
SQLite por unidade e período.

O replay de Goiás, UnB e UFRJ cobriu Controle, formulário e relatório.
O acervo preservou as respostas. O corpo original do POST e o ensaio
da CLI em treinamento seguem sem verificação.
[Contrato](../contracts/cli/unidade-estatisticas.md) ·
[PR #1181](https://github.com/franklinbaldo/ies/pull/1181) ·
[Replay](https://github.com/franklinbaldo/ies/actions/runs/47890212538) ·
[CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47890219074)
