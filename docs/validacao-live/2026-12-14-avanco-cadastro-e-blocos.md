---
type: SEIObservation
title: Validação live — Avanço de cadastro listar-prioridades e bloco incluir (14/12/2026)
description: Registro da validação sintética e ao vivo nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb NOT_RUN) para cadastro listar-prioridades e extensões de bloco incluir (--documento repetível e --disponibilizar)
---

# Validação live — Avanço de cadastro e inclusão em blocos (14/12/2026)

Registro incremental da validação em instalações públicas de treinamento do SEI
para os comandos e flags desta entrega (`ies cadastro listar-prioridades` e
ampliações de `ies bloco incluir`), antes da consolidação em produção.

## Conectividade inicial das instalações de treinamento

- `pen1`, `pen2`, `pen3`, `pen4`: alcançáveis via HTTPS (`ies --json login` OK).
- `ufrj`: alcançável via HTTPS (`ies --json login` OK).
- `go`: alcançável via HTTPS (`ies --json login` OK).
- `unb`: timeout de conexão TLS na rede externa atual (registrada como `NOT_RUN` quando persistir indisponível).

## Escopo desta entrega

1. `ies cadastro listar-prioridades`: descoberta dos valores configurados em `selTipoPrioridade` na unidade ativa para uso com `--prioridade` em `processo criar` e `processo alterar`.
2. `ies bloco incluir BLOCO`: extensão da inclusão de documentos em bloco de assinatura (`--disponibilizar` via `sbmIncluirDisponibilizar` e seleção múltipla por `--documento` repetível em `frmBlocoEscolher`).

## 1. `ies cadastro listar-prioridades` (validado ao vivo)

Executado com `./target/debug/ies --json cadastro listar-prioridades` a frio e aquecido (reúso do índice):

| Origem | Unidade | Total | Prioridades observadas | Requisições (frio / aquecido) | Resultado |
| --- | --- | --- | --- | --- | --- |
| `pen1` | `TESTE` | `0` | `[]` | `4 / 3` | OK (`rc=0`) |
| `pen2` | `TESTE` | `0` | `[]` | `4 / 3` | OK (`rc=0`) |
| `pen3` | `TESTE` | `0` | `[]` | `4 / 3` | OK (`rc=0`) |
| `pen4` | `TESTE` | `0` | `[]` | `4 / 3` | OK (`rc=0`) |
| `ufrj` | `PR-P` | `6` | PcD, Idoso 60–80, Idoso >80, Doença Grave, ECA, Licença Ambiental | `4 / 3` | OK (`rc=0`) |
| `go` | `CGE/GETEC-18153` | `3` | `alta` (`1`), `média` (`2`), `baixa` (`3`) | `4 / 3` | OK (`rc=0`) |
| `unb` | — | — | — | — | `NOT_RUN` (timeout TLS externo) |

## 2. `ies bloco incluir BLOCO --documento DOC1 --documento DOC2 [--disponibilizar]` (validado ao vivo)

Para cada instalação alcançável foram criados processo temporário, 2 despachos e bloco de assinatura descartável; executou-se prévia sem `--confirmar`, confirmação única com `--confirmar`, releitura independente com `ies --json bloco BLOCO` e repetição idempotente com `--confirmar`, seguida de cancelamento de disponibilização (quando aplicável), retirada dos documentos, exclusão do bloco, exclusão dos documentos e conclusão do processo.

| Origem | `--disponibilizar` (`--para`) | Requisições (prévia / conf.) | Estado final na releitura | Itens comprovados | Idempotência (`alterado:false`) | Resultado |
| --- | --- | --- | --- | --- | --- | --- |
| `ufrj` | sim (`ADCENTRAL`) | `5 / 8` | `Disponibilizado` | 2 documentos | OK | OK (`rc=0`) |
| `go` | não | `5 / 8` | `Gerado` | 2 documentos | OK | OK (`rc=0`) |
| `pen1` | não | `5 / 8` | `Gerado` | 2 documentos | OK | OK (`rc=0`) |
| `pen2` | não | `5 / 8` | `Gerado` | 2 documentos | OK | OK (`rc=0`) |
| `pen3` | não | `5 / 8` | `Gerado` | 2 documentos | OK | OK (`rc=0`) |
| `pen4` | não | `5 / 8` | `Gerado` | 2 documentos | OK | OK (`rc=0`) |
| `unb` | — | — | — | — | — | `NOT_RUN` (timeout TLS externo) |

## Liberação para produção

- `ies cadastro listar-prioridades`: operação somente leitura.
- `ies bloco incluir --documento ... [--disponibilizar]`: utiliza `Escrita::BlocoIncluirDocumento`, com `aprovada_em_treinamento() == true` em `src/origem_de_treinamento.rs` e habilitada para uso em produção após os ensaios acima.
