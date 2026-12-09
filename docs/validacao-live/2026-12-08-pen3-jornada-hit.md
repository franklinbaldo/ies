---
type: SEIObservation
title: Jornada no terminal da caixa ao recibo no PEN3
description: Leitura no terminal, anexação, assinatura e tramitação da CLI no PEN3 de treinamento
---

# Da caixa ao recibo no terminal do PEN3

O ensaio usa a saída em texto do IES. Os painéis e tabelas que o Todos
renderiza com Rich servem como referência de apresentação.
[CLI do Todos](https://github.com/franklinbaldo/todos/blob/main/src/todos/cli.py)

Em 8 de dezembro de 2026, a CLI Windows consultou o painel de controle
na unidade `TESTE` do PEN3 de treinamento. Recebidos mostraram as faixas
1–100 e 101–172 de 172. Gerados mostraram as faixas 1–100 e 101–131 de
131. A saída sinalizou leitura parcial nas quatro páginas.
Os nomes dos campos de domínio de `--json` do painel e das listas
conferiram com os do build `ace25894` na mesma sessão.

Na primeira página de gerados, o comando exibido para
`98390.000107/2026-53` abriu o processo. A saída indicou a remessa mais
recente para `TESTE_1_1` e ofereceu o comando que abriu o despacho
`0001084`. A releitura do despacho mostrou a assinatura e a referência
ao anexo `0001083`.

## Recibos de escrita em treinamento

A CLI criou e releu o processo descartável `98390.000108/2026-06`.
Cada escrita usou prévia, uma confirmação e releitura.

| Operação | Resultado |
| --- | --- |
| Incluir PDF | `PASS`. O recibo publicou o número `0001085` relido na árvore. O SHA-256 do PDF baixado coincidiu com o do arquivo local. |
| Assinar | `PASS`. A árvore mostrou a nova assinatura nativa no despacho `0001086`. A consulta do documento com `--sem-cache` leu a assinatura. |
| Tramitar | `PASS` pela origem. O recibo identificou `TESTE` e `TESTE_1_1` na releitura. O histórico completo registrou a remessa de `TESTE`. |
| Conferir pelo destino | `NOT_RUN`. Os perfis disponíveis só ofereceram `TESTE`. Uma segunda sessão de origem releu o despacho assinado após a remessa. |

O ensaio usou o [build Windows de `b227a4f32`](https://github.com/franklinbaldo/ies/actions/runs/48114153212).
SHA-256 do executável:
`e78d8a3da7c150166bae1369207139758080aec92cc635688a623b1e4b777985`.
SHA-256 do PDF sintético:
`3701246601d9d8a57b376a8e854f7bd945f0d6f5ffd6e8d005b8f47d94a18813`.
As capturas brutas ficam em armazenamento privado.

## Reproduzir a jornada

No Linux ou macOS, execute o teste da CLI com dados sintéticos para
seguir o painel, a caixa, o processo e o documento no anti-IES:

```sh
cargo test --locked --test aies_comentarios_cli jornada_hit_
```

Para reproduzir no anti-IES os quadros observados no PEN3, configure
`IES_ACERVO_CACHE` com o acervo verificado e execute:

```sh
cargo test --locked --bin ies replay_painel_de_controle_pen3_no_anti_ies -- --ignored
```

[Cassette do painel do PEN3](../../cassettes/pen3/unidade-painel-controle-pen3--057576108a41.md) ·
[Replay dos painéis](https://github.com/franklinbaldo/ies/actions/runs/48114748179) ·
[Replay de tramitação](https://github.com/franklinbaldo/ies/actions/runs/48115429187) ·
[Replay de assinatura](https://github.com/franklinbaldo/ies/actions/runs/48115436366)
