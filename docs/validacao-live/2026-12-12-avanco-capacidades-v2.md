---
type: SEIObservation
title: Avanço e validação ao vivo de capacidades do IES em treinamento para produção (13/12/2026)
description: Plano e registro vivo da investigação, implementação e validação ao vivo nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb conforme disponibilidade) para ampliar capacidades da CLI e liberar uso em produção
---

# Avanço de capacidades do IES — treinamento para produção

Ensaios nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões privadas `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, confirmação única (`--confirmar`, sem retry automático) e releitura independente antes de liberar para produção. Nenhum cookie, senha, `infra_hash` ou URL assinada é registrado.

## Conectividade inicial

- `pen1` (`https://sei.orgao1.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen2` (`https://sei.orgao2.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen3` (`https://sei.orgao3.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen4` (`https://sei.orgao4.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `ufrj` (`https://teste.sei.tic.ufrj.br/sei`): acessível (`HTTP 301`).
- `go` (`https://seitreinamento.go.gov.br/sei`): acessível (`HTTP 301`).
- `unb` (`https://sei.treinamento.unb.br/sei`): `NOT_RUN` (timeout/erro de conexão HTTPS `000`).

## Frentes planejadas

> Nota de integração: a Frente 1 (`ies documento criar` com `--observacao`, `--nome-arvore` e `--numero`) e `ies bloco criar|concluir|excluir --tipo assinatura|interno|reuniao` foram integradas na `main` pelo PR #1728 (`d07141f`). Este registro preserva a validação ao vivo integral das 3 frentes nas 6 instalações alcançáveis; após rebase sobre a `main`, este PR entrega a Frente 2 (`ies processo criar --observacao` e `--assunto`) e completa o ciclo de vida tipado com `ies bloco reabrir --tipo assinatura|interno|reuniao`.

1. **`ies documento criar`**:
   - Suporte aos metadados cadastrais adicionais oferecidos em `frmDocumentoCadastro` (`--observacao`, `--nome-arvore`, `--numero`), mantendo prévia, confirmação única e releitura independente em produção.
2. **`ies processo criar`**:
   - Suporte aos metadados cadastrais adicionais oferecidos em `frmProcedimentoCadastro` (`--observacao`, `--assunto` via autocomplete quando aplicável).
3. **`ies bloco criar` e ciclo de vida de blocos `interno` / `reuniao`**:
   - Investigar nas instalações reais de treinamento a criação (`--tipo assinatura|interno|reuniao`) e operações de ciclo de vida (`concluir`, `reabrir`, `excluir`) oferecidas pelo SEI para blocos internos e de reunião, implementando e validando ao vivo.
4. **Validação ao vivo nas instalações de treinamento e liberação em produção**:
   - Exercitar prévia, `--confirmar`, releitura independente e limpeza de dados descartáveis em `pen1..pen4`, `ufrj` e `go`.

## Frente 1 — `ies documento criar --observacao` e `--nome-arvore` (PASS em 6/6 alcançáveis)

Ampliado `ies documento criar` para aceitar `--observacao TEXTO` (`txaObservacoes`, normalização LF em CLI/JSON e CRLF no POST, limite 1.000 UTF-16) e `--nome-arvore TEXTO` (`txtNomeArvore`, limite `maxlength` / 50 UTF-16). Na confirmação via árvore, `conferir_criacao_com_nome_arvore` exige `{TIPO} {NOME} ({SEI})` ou `{TIPO} {SERIE} {NOME} ({SEI})`. Ambas as opções já estão liberadas para produção (comportamento validado em `documento_gerar`).

| Instalação | Processo descartável | SEI criado | Rótulo na árvore | Prévia / Confirmação | Releitura (`documento --com-propriedades`) | Limpeza | Status |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `pen1` | `043610/2026-45` | `0012717` | `Despacho ArvF1 (0012717)` | 5 / 8 req | `nome_na_arvore="ArvF1"`, `observacoes="Obs L1\nObs L2"` | `documento excluir` + `processo excluir` OK | **PASS** |
| `pen2` | `98290.000188/2026-10` | `0002226` | `Despacho ArvF1 (0002226)` | 6 / 8 req | `nome_na_arvore="ArvF1"`, `observacoes="Obs L1\nObs L2"` | `documento excluir` + `processo excluir` OK | **PASS** |
| `pen3` | `98390.000137/2026-60` | `0001124` | `Despacho ArvF1 (0001124)` | 6 / 8 req | `nome_na_arvore="ArvF1"`, `observacoes="Obs L1\nObs L2"` | `documento excluir` + `processo excluir` OK | **PASS** |
| `pen4` | `98490.000156/2026-68` | `0000977` | `Despacho ArvF1 (0000977)` | 6 / 8 req | `nome_na_arvore="ArvF1"`, `observacoes="Obs L1\nObs L2"` | `documento excluir` + `processo excluir` OK | **PASS** |
| `ufrj` | `99079.901868/2026-20` | `0003261` | `Despacho ArvF1 (0003261)` | 6 / 8 req | `nome_na_arvore="ArvF1"`, `observacoes="Obs L1\nObs L2"` | `documento excluir` + `processo excluir` OK | **PASS** |
| `go` | `202611867000214` | `8449063` | `Despacho 117 ArvF1 (8449063)` | 6 / 8 req | `nome_na_arvore="ArvF1"`, `observacoes="Obs L1\nObs L2"` | `documento excluir` + `processo excluir` OK | **PASS** |
| `unb` | — | — | — | — | — | — | **NOT_RUN** (`000` timeout) |

## Frente 2 — `ies processo criar --observacao` e `--assunto` (PASS em 6/6 alcançáveis)

Ampliado `ies processo criar` para aceitar `--observacao TEXTO` (`txaObservacoes`, LF em CLI/JSON, CRLF no POST, limite 1.000 UTF-16, preservando campo único em `cadastro_goias`) e `--assunto CODIGO` (repetível, resolvido via `assunto_auto_completar_RI1223`, adicionado sem duplicar IDs ao assunto sugerido em `hdnAssuntos`). Na releitura pós-POST (`verificacao_apos_post`), a CLI confere `propriedades.observacoes` e todos os IDs de assunto gravados. Ambas as opções estão liberadas para produção.

| Instalação | Processo descartável | Assunto adicional (`--assunto`) | Prévia / Confirmação | Releitura (`processo --ids-propriedades`) | Limpeza | Status |
| --- | --- | --- | --- | --- | --- | --- |
| `pen1` | `043611/2026-90` | `002.01` | 4 / 9 req | `observacoes="Obs F2 L1\nObs F2 L2"` + assunto `002.01` | `processo excluir` OK | **PASS** |
| `pen2` | `98290.000189/2026-64` | `002.01` | 4 / 9 req | `observacoes="Obs F2 L1\nObs F2 L2"` + assunto `002.01` | `processo excluir` OK | **PASS** |
| `pen3` | `98390.000138/2026-12` | `002` | 4 / 9 req | `observacoes="Obs F2 L1\nObs F2 L2"` + assunto `002` | `processo excluir` OK | **PASS** |
| `pen4` | `98490.000157/2026-11` | `002` | 4 / 9 req | `observacoes="Obs F2 L1\nObs F2 L2"` + assunto `002` | `processo excluir` OK | **PASS** |
| `ufrj` | `99079.901869/2026-74` | `00.01.05` | 4 / 9 req | `observacoes="Obs F2 L1\nObs F2 L2"` + assunto `00.01.05` | `processo excluir` OK | **PASS** |
| `go` | `202611867000215` | `09.03.02.11` | 4 / 9 req | `observacoes="Obs F2 L1\nObs F2 L2"` + assunto `09.03.02.11` | `processo excluir` OK | **PASS** |
| `unb` | — | — | — | — | — | **NOT_RUN** (`000` timeout) |

## Frente 3 — `ies bloco criar/concluir/reabrir/excluir` para `interno` e `reuniao` (PASS em 6/6 alcançáveis)

Ampliado `ies bloco criar`, `concluir`, `reabrir` e `excluir` com `--tipo assinatura|interno|reuniao` (`assinatura` por padrão, via ações e listas tipadas de assinatura, interno e reunião; na `main`, o contrato explícito `--tipo` substituiu a autodescoberta preservando os orçamentos sem `--tipo`). Em todas as 6 instalações alcançáveis foram validados ao vivo prévia + `--confirmar` de criação (`interno` e `reuniao`), leitura individual (`bloco N`), conclusão, reabertura e exclusão dos blocos descartáveis criados. Liberado para produção.

| Instalação | Bloco interno | Bloco reunião | `criar` (prévia + confirmar) | `concluir` / `reabrir` | `excluir` (limpeza) | Status |
| --- | --- | --- | --- | --- | --- | --- |
| `pen1` | `81` | `82` | PASS (`interno` + `reuniao`) | PASS (`--tipo` e lista tipada) | PASS (`excluido=true`) | **PASS** |
| `pen2` | `18` | `19` | PASS (`interno` + `reuniao`) | PASS (`--tipo` e lista tipada) | PASS (`excluido=true`) | **PASS** |
| `pen3` | `25` | `26` | PASS (`interno` + `reuniao`) | PASS (`--tipo` e lista tipada) | PASS (`excluido=true`) | **PASS** |
| `pen4` | `16` | `17` | PASS (`interno` + `reuniao`) | PASS (`--tipo` e lista tipada) | PASS (`excluido=true`) | **PASS** |
| `ufrj` | `509` | `510` | PASS (`interno` + `reuniao`) | PASS (`--tipo` e lista tipada) | PASS (`excluido=true`) | **PASS** |
| `go` | `275426` | `275427` | PASS (`interno` + `reuniao`) | PASS (`--tipo` e lista tipada) | PASS (`excluido=true`) | **PASS** |
| `unb` | — | — | — | — | — | **NOT_RUN** (`000` timeout) |


