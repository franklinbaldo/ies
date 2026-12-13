---
type: SEIObservation
title: Avanço e validação ao vivo de --todas em buscas/destinos e opções de duplicação para produção (13/12/2026)
description: Registro da implementação em IES/anti-IES/iesei e validação ao vivo nas seis instalações públicas de treinamento alcançáveis antes de confirmar liberação em produção
---

# Avanço de capacidades do IES — busca, destinos e duplicação (13/12/2026)

Ensaios realizados nas instalações públicas de treinamento
([credenciais públicas](../interfaces/credenciais-de-treinamento.md)),
com sessões privadas `0700`/`0600` fora do repositório, prévia explícita antes de cada escrita, no máximo um POST mutador por `--confirmar` e releitura independente em seguida. Nenhum cookie, senha, `infra_hash` ou URL assinada foi gravado no repositório.

## Frentes entregues

1. **Coleta multipágina (`--todas`) em `ies processo buscar` e `ies documento buscar`** ([`todas.rs`](../../src/pesquisa_web/fluxo/todas.rs)):
   - Incompatível com `--pagina` e `--continuar`; percorre `2..=paginas` em sequência preservando filtros e eco HTML, conferindo estabilidade de `total_declarado` e continuidade exata de `faixa_observada`, omitindo `continuacao` e `proxima_pagina` no JSON.
   - E2E contra anti-IES em [`tests/aies_documento_buscar_cli/todas.rs`](../../tests/aies_documento_buscar_cli/todas.rs).
2. **Coleta multipágina (`--todas`) em `ies unidade listar-destinos`** ([`destinos.rs`](../../src/unidade_lupa/fluxo/destinos.rs)):
   - Incompatível com `--pagina`; suporta `--para envio|bloco`, `--orgao`, `--sigla` e `--descricao`, reunindo todas as páginas com conferência de estabilidade de `total`/`paginas`, unicidade de IDs e omissão de `pagina` no JSON.
   - E2E contra anti-IES em [`lupa_go.rs`](../../tests/aies_grupo_envio_criar_cli/lupa_go.rs).
3. **`ies processo duplicar --interessado <NOME> --com-relacionados`** ([`processo_duplicar.rs`](../../src/processo_duplicar.rs)):
   - Resolve contato único via `contato_auto_completar_contexto_RI1225` (`objAutoCompletarInteressado`) em [`interessados.rs`](../../src/processo_criar/interessados.rs) antes da prévia ou confirmação (falhando fechado em ausente/ambíguo sem POST de duplicação) e envia `chkSinProcessosRelacionados=on` quando `--com-relacionados` é pedido.
   - Suporte completo em `iesei` ([`multiplo.rs`](../../crates/iesei/src/duplicacao_processo/multiplo.rs)), `anti-ies` ([`processo_duplicacao.rs`](../../crates/anti-ies/src/processo_duplicacao.rs)) e E2E em [`duplicacao_opcoes.rs`](../../tests/aies_processo_criar_cli/duplicacao_opcoes.rs).

## Liberação em produção

- `ies processo buscar --todas`, `ies documento buscar --todas` e `ies unidade listar-destinos --todas` são leituras Web já liberadas para qualquer instalação autorizada.
- [`src/origem_de_treinamento.rs`](../../src/origem_de_treinamento.rs) mantém `Escrita::ProcessoDuplicar` liberada em produção (`aprovada_em_treinamento() == true`), cobrindo `processo duplicar` com `--interessado` e `--com-relacionados` ([`cli_origem_treinamento.rs`](../../tests/cli_origem_treinamento.rs)).

## Validação ao vivo por instalação (13/12/2026)

| Instalação | `processo buscar --todas` | `documento buscar --todas` | `unidade listar-destinos --todas` | `processo duplicar --interessado --com-relacionados` (prévia / confirmar / releituras / limpeza) |
| --- | --- | --- | --- | --- |
| `pen1` (`TESTE`) | **PASS** `23/23` (3 págs, `4` reqs); zero `2` reqs | **PASS** `27/27` (3 págs, `4` reqs); zero `2` reqs | **PASS** envio `5/5` (`1` req), bloco `4/4` (`4` reqs) | **PASS** prévia (`4` reqs), confirmar (`7` reqs, `043720/2026-15`); props `ADILSON RICARDO DA SILVA` + `relacionar` `sem_efeito: true`; concluídos `043718`, `043719`, `043720/2026-15` |
| `pen2` (`TESTE`) | **PASS** `38/38` (4 págs, `5` reqs); zero `2` reqs | **PASS** `10/10` (1 pág, `2` reqs); zero `2` reqs | **PASS** envio `3/3` (`1` req), bloco `2/2` (`4` reqs) | **PASS** prévia (`4` reqs), confirmar (`7` reqs, `98290.000213/2026-65`); props `ADILSON RICARDO DA SILVA` + `relacionar` `sem_efeito: true`; concluídos `.211`, `.212`, `.213` |
| `pen3` (`TESTE`) | **PASS** `41/41` (5 págs, `6` reqs); zero `2` reqs | **PASS** `31/31` (4 págs, `5` reqs); zero `2` reqs | **PASS** envio `3/3` (`1` req), bloco `2/2` (`4` reqs) | **PASS** prévia (`4` reqs), confirmar (`7` reqs, `98390.000166/2026-21`); props `ABACATI` + `relacionar` `sem_efeito: true`; concluídos `.164`, `.165`, `.166` |
| `pen4` (`TESTE`) | **PASS** `38/38` (4 págs, `5` reqs); zero `2` reqs | **PASS** `41/41` (5 págs, `6` reqs); zero `2` reqs | **PASS** envio `3/3` (`1` req), bloco `2/2` (`4` reqs) | **PASS** prévia (`4` reqs), confirmar (`7` reqs, `98490.000183/2026-31`); props `abcd teste` + `relacionar` `sem_efeito: true`; concluídos `.181`, `.182`, `.183` |
| `ufrj` (`PR-P`) | **PASS** `56/56` (6 págs, `7` reqs); zero `2` reqs | **PASS** `--texto portaria`: `26/26` (3 págs, `4` reqs); zero `2` reqs | **PASS** envio `28/28` (`1` req), bloco `29/29` (`4` reqs) | **PASS** prévia (`4` reqs), confirmar (`7` reqs, `99079.901902/2026-66`); props `afraz` + `relacionar` `sem_efeito: true`; concluídos `.901900`, `.901901`, `.901902` |
| `go` (`CGE/GETEC-18153`) | **PASS** `--de 13/12/2026 --ate 13/12/2026`: `27/27` (3 págs, `4` reqs); zero `2` reqs | **PASS** `43/43` (5 págs, `6` reqs); zero `2` reqs | **PASS** `--sigla GER`: envio `171/171` (4 págs, `4` reqs), bloco `172/172` (4 págs, `7` reqs) | **PASS** prévia (`4` reqs), confirmar (`7` reqs, `202611867000249`); props `02735267156 - Cb 36.874 Cleyton Flores da Silva` + `relacionar` `sem_efeito: true`; concluídos `247`, `248`, `249` |
| `unb` | `NOT_RUN` (`curl (28)` timeout em 10 s) | `NOT_RUN` | `NOT_RUN` | `NOT_RUN` |
