---
type: SEIObservation
title: Avanço de capacidades do IES — reabertura programada, notificação e validações em treinamento (13/12/2026)
description: Registro da implementação em IES e anti-IES/iesei e validação ao vivo nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb NOT_RUN por timeout externo)
---

# Avanço de capacidades do IES — reabertura programada e notificação por e-mail (13/12/2026)

Ensaios realizados nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)) com sessões efêmeras `0700` e arquivos `0600` em `/tmp` (removidos ao término), seguindo prévia explícita, confirmação única com `--confirmar`, releitura independente e conclusão de limpeza de todos os processos descartáveis criados. Nenhuma credencial, cookie, senha, `infra_hash` ou URL assinada foi gravada no repositório.

## Conectividade

- `pen1` (`https://sei.orgao1.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen2` (`https://sei.orgao2.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen3` (`https://sei.orgao3.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen4` (`https://sei.orgao4.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `ufrj` (`https://teste.sei.tic.ufrj.br/sei`): acessível (`HTTP 301`).
- `go` (`https://seitreinamento.go.gov.br/sei`): acessível (`HTTP 301`).
- `unb` (`https://sei.treinamento.unb.br/sei`): `NOT_RUN` (timeout externo de conexão HTTPS).

## Capacidades entregues e validadas

1. **`ies processo concluir` — reabertura programada (`--reabrir-ate DD/MM/AAAA`, `--reabrir-dias N`, `--reabrir-dias-uteis`)**:
   - Submete `rdoConcluir=V` e os controles `*ReaberturaProgramada` em `frmDesentranharDocumento` (`procedimento_concluir`).
   - Recusa antes de escrita com `ReaberturaProgramadaNaoOferecida` na forma `funcao` (SEI 4.0) ou quando `rdoConcluir=V`/controles de prazo não estão habilitados.
2. **`ies processo enviar` — notificação por e-mail (`--notificar-email`) e reabertura programada (`--reabrir-ate`, `--reabrir-dias`, `--reabrir-dias-uteis`)**:
   - Submete `chkSinEnviarEmailNotificacao` e os controles `*ReaberturaProgramada` em `frmAtividadeListar` (`procedimento_enviar`), inclusive com `--grupo`.
   - `--reabrir-*` conflita com `--manter-aberto` no parser do `clap` (saída `2`, zero requisições) e no fluxo (`ReaberturaComManterAberto`).
3. **Alinhamento vertical (`iesei`, `anti-ies`, CLI E2E)**:
   - Migração SQLite `0096_reabertura_notificacao.sql` (`sim_reabertura_programada`, `sim_envio_notificacao`, `PRAGMA user_version = 96`).
   - Simulação fiel em `anti-ies` para conclusão com `rdoConcluir=V` e envio com notificação/reabertura, coberta por testes unitários e testes E2E da CLI real (`aies_processo_enviar_cli`).

## Resultados ao vivo por instalação (13/12/2026)

| Instalação | Processo(s) descartável(is) | `concluir --reabrir-*` | `enviar --notificar-email` | `enviar --reabrir-*` | Limpeza |
| --- | --- | --- | --- | --- | --- |
| `pen1` (`TESTE`) | `043672/2026-57`, `043673/2026-00` | **PASS** prévia e `--confirmar` (`--reabrir-dias 5 --reabrir-dias-uteis`), `reabrir --confirmar` e releitura `aberto_em: []` | **PASS** prévia e `--confirmar` com `--manter-aberto` (`TESTE`, `TESTE_1_1`) | **PASS** prévia (`--reabrir-dias 3`, usuário tem apenas `TESTE`) | Concluídos em `TESTE` (`[]` em `043673/2026-00`) |
| `pen2` (`TESTE`) | `98290.000203/2026-20` | **PASS** prévia e `--confirmar` (`--reabrir-dias 5 --reabrir-dias-uteis` e `--reabrir-ate 20/12/2026`), `reabrir --confirmar` e releitura | **PASS** prévia e `--confirmar` com `--manter-aberto` (`TESTE`, `TESTE_1_1`) | **PASS** prévia (`--reabrir-dias 3 --reabrir-dias-uteis`) | Concluído em `TESTE` |
| `pen3` (`TESTE`) | `98390.000151/2026-63` | **PASS** prévia e `--confirmar` (`--reabrir-dias 5 --reabrir-dias-uteis` e `--reabrir-ate 20/12/2026`), `reabrir --confirmar` e releitura | **PASS** prévia e `--confirmar` com `--manter-aberto` (`TESTE`, `TESTE_1_1`) | **PASS** prévia (`--reabrir-dias 3 --reabrir-dias-uteis`) | Concluído em `TESTE` |
| `pen4` (`TESTE`) | `98490.000172/2026-51` | **PASS** prévia e `--confirmar` (`--reabrir-dias 5 --reabrir-dias-uteis` e `--reabrir-ate 20/12/2026`), `reabrir --confirmar` e releitura | **PASS** prévia e `--confirmar` com `--manter-aberto` (`TESTE`, `TESTE_1_1`) | **PASS** prévia (`--reabrir-dias 3 --reabrir-dias-uteis`) | Concluído em `TESTE` |
| `ufrj` (`PR-P` → `ADCENTRAL`) | `99079.901890/2026-70` | **PASS** prévia e `--confirmar` (`--reabrir-dias 5 --reabrir-dias-uteis` e `--reabrir-ate 20/12/2026`), `reabrir --confirmar` e releitura | **PASS** prévia e `--confirmar` (`ADCENTRAL`) | **PASS** `--confirmar` (`--reabrir-dias 3 --reabrir-dias-uteis`) + releitura em `ADCENTRAL` via `unidade trocar` | Concluído em `ADCENTRAL`, sessão restaurada para `PR-P` |
| `go` (`CGE/GETEC-18153` → `SEAD/CDE-09516`) | `202611867000238` | Prévia **PASS** (`forma: "tela"`); `--confirmar` (`--reabrir-dias 5 --reabrir-dias-uteis`) devolveu HTTP 500 externo `"Falha na conexão com o Web Service do Veículo de Publicação."`, tratado sem retry como `ConclusaoNaoAplicada` (`aberto_em` preservado); conclusão simples **PASS** | **PASS** prévia e `--confirmar` (`SEAD/CDE-09516`) | **PASS** prévia e `--confirmar` (`--reabrir-ate 20/12/2026`) + releitura em `SEAD/CDE-09516` | Concluído em `SEAD/CDE-09516`, sessão restaurada para `CGE/GETEC-18153` |
| `unb` | — | `NOT_RUN` (timeout de rede) | `NOT_RUN` | `NOT_RUN` | — |

## Observações estruturais

- `pen1` já responde com a forma `tela` (SEI 5.0.4) para `procedimento_concluir` e `procedimento_enviar`, aceitando `rdoConcluir=V`, `chkSinEnviarEmailNotificacao` e `rdoPrazoReaberturaProgramada`.
- A conclusão com reabertura programada remove a unidade da sessão de `aberto_em` imediatamente (comprovado em `pen1..pen4` e `ufrj`), enquanto `ies unidade retornos` segue dedicado ao módulo de Retorno Programado (e não lista reaberturas agendadas pela própria unidade).
- Em `go` (SEI 5.0.3), o envio confirmado com `--notificar-email --reabrir-ate 20/12/2026` e a conclusão simples funcionaram normalmente; apenas o POST de `concluir` com `--reabrir-dias 5 --reabrir-dias-uteis` encontrou erro HTTP 500 de integração externa do ambiente de treinamento (`Veículo de Publicação`), evidenciando o comportamento seguro fail-closed (`ConclusaoNaoAplicada`, sem repetição automática de POST).
- Todas as variantes em [`origem_de_treinamento.rs`](../../src/origem_de_treinamento.rs) já contemplam `processo concluir` e `processo enviar` em produção.
