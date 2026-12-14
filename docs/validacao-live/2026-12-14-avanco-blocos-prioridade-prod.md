---
type: SEIObservation
title: Avanço de blocos (--grupo/--para) e prioridade de processo em treinamento para produção (14/12/2026)
description: Registro vivo de investigação, implementação, validação E2E e ensaios nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb NOT_RUN por timeout de rede) para bloco criar --grupo/--para, bloco alterar --grupo e prioridade de processo em processo criar, processo NUP e processo alterar
---

# Avanço de blocos e prioridade de processo — treinamento para produção (14/12/2026)

Ensaios realizados nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões privadas `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, no máximo um envio mutador por `--confirmar` (sem retry automático), releitura independente do efeito e exclusão dos blocos e processos descartáveis ao final. Nenhum cookie, senha, `infra_hash` ou URL assinada foi gravado no repositório.

## Conectividade inicial das instalações

- `pen1` (`https://sei.orgao1.tramita.processoeletronico.gov.br/sei`): acessível (`login`: 6 requisições).
- `pen2` (`https://sei.orgao2.tramita.processoeletronico.gov.br/sei`): acessível (`login`: 6 requisições).
- `pen3` (`https://sei.orgao3.tramita.processoeletronico.gov.br/sei`): acessível (`login`: 6 requisições).
- `pen4` (`https://sei.orgao4.tramita.processoeletronico.gov.br/sei`): acessível (`login`: 6 requisições).
- `ufrj` (`https://teste.sei.tic.ufrj.br/sei`): acessível (`login`: 6 requisições).
- `go` (`https://seitreinamento.go.gov.br/sei`): acessível (`login`: 7 requisições, espaçando comandos para evitar WAF).
- `unb` (`https://sei.treinamento.unb.br/sei`): `NOT_RUN` (timeout externo de conexão HTTPS acima de 20s).

## Frente A — `bloco criar --grupo --para` e `bloco alterar --grupo`

Observação prévia dos formulários `frmBlocoCadastro` confirmou `selGrupoBloco` nos três tipos (`assinatura`, `interno`, `reuniao`) e `txtUnidade` / `hdnIdUnidade` / `selUnidades` / `hdnUnidades` / `unidade_auto_completar_outras` em `assinatura` e `reuniao`, enquanto `interno` não publica destinos (`--para` recusado antes de qualquer escrita).

| Instalação | Tipos / Grupo / Destino ensaiados | `bloco criar --grupo --para` + filtro `--grupo` | `bloco alterar --grupo` (troca e limpeza `Nenhum`) | Limpeza (`bloco excluir --confirmar`) |
| --- | --- | --- | --- | --- |
| `pen1` | `assinatura` (`139`), `interno` (`140`), `reuniao` (`141`) · `GrupoIESLive` (`11`) → `BLOCO DE TESTE` (`2`) · `TESTE_1_1` (`110000002`) | **PASS** nos 3 tipos (`interno --para` recusado antes de POST) | **PASS** (`11 → 2 → null`) nos 3 tipos | **PASS** (blocos `139`, `140`, `141` excluídos) |
| `pen2` | `assinatura` (`41`) · `GrupoIESLive` (`5`) · `TESTE_1_1` (`110000002`) | **PASS** | **PASS** (`5 → null`) | **PASS** (bloco `41` excluído) |
| `pen3` | `assinatura` (`52`) · `GrupoIESLive` (`4`) · `TESTE_1_1` (`110000002`) | **PASS** | **PASS** (`4 → null`) | **PASS** (bloco `52` excluído) |
| `pen4` | `assinatura` (`43`) · 0 grupos cadastrados · `TESTE_1_1` (`110000002`) | **PASS** (`--para` OK; `--grupo` recusado com `GrupoDeBlocoNaoEncontrado`) | — | **PASS** (bloco `43` excluído) |
| `ufrj` | `assinatura` (`543`), `reuniao` (`544`) · `GrupoIESLive` (`22`) → `Tecnólogas Unidade 1` (`16`) · `PR-P/COPESS` (`110000943`) | **PASS** nos 2 tipos | **PASS** (`22 → 16 → null`) nos 2 tipos | **PASS** (blocos `543`, `544` excluídos) |
| `go` | `assinatura` (`275446`) · `GrupoIESLive` (`77`) · `CGE/GAB-05453` (`5453`) | **PASS** | **PASS** (`77 → null`) | **PASS** (bloco `275446` excluído) |
| `unb` | — | `NOT_RUN` | `NOT_RUN` | — |

## Frente B — Prioridade de processo (`selTipoPrioridade`) em criação, leitura e alteração

Leitura de `frmProcedimentoCadastro` confirmou `selTipoPrioridade` configurado em `ufrj` (6 prioridades efetivas além de `null`) e `go` (3 prioridades: `1=alta`, `2=média`, `3=baixa`), enquanto `pen1`..`pen4` publicam somente a opção `null`.

| Instalação | Processo descartável | `processo criar --prioridade` + releitura `processo NUP` | `processo alterar --prioridade` (singular e limpeza composta `--prioridade nenhuma`) | Limpeza (`processo excluir --confirmar`) |
| --- | --- | --- | --- | --- |
| `ufrj` | `99079.901928/2026-12` (`id=5469`) | **PASS** (prévia 3 reqs, criação 8 reqs com PcD, releitura 2 reqs) | **PASS** (PcD → Idoso 7 reqs + releitura; composta `nenhuma` + especificação 7 reqs → `prioridade: null`) | **PASS** (processo excluído em 6 reqs) |
| `go` | `202611867000265` (`id=8462972`) | **PASS** (prévia 3 reqs, criação 8 reqs com `alta`, releitura 2 reqs) | **PASS** (`alta` → `média` 7 reqs + releitura; composta `nenhuma` + especificação 7 reqs → `prioridade: null`) | **PASS** (processo excluído em 6 reqs) |
| `pen1`..`pen4` | — | Prévia `--prioridade 1` recusada antes de qualquer POST com `Prioridade(PrioridadeNaoEncontrada)` | — | — |
| `unb` | — | `NOT_RUN` | `NOT_RUN` | — |

## Liberação em produção

- `Escrita::BlocoCriar`, `Escrita::BlocoAlterarDestino`, `Escrita::ProcessoAlterar` (`src/origem_de_treinamento.rs`) e `ies processo criar` permanecem habilitados em produção após aprovação nas seis instalações de treinamento alcançáveis (`unb` mantida como `NOT_RUN`).
