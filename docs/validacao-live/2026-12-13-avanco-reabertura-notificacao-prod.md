---
type: SEIObservation
title: Avanço de capacidades do IES — reabertura programada, notificação e validações em treinamento (13/12/2026)
description: Plano e registro vivo da investigação, implementação em IES e anti-IES/iesei, validação nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb NOT_RUN por timeout de rede) e liberação para produção
---

# Avanço de capacidades do IES — treinamento para produção (13/12/2026)

Ensaios nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões privadas `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, no máximo um envio mutador com `--confirmar` (sem retry automático) e releitura independente antes da liberação para produção. Nenhum cookie, senha, `infra_hash` ou URL assinada é registrado.

## Conectividade inicial

- `pen1` (`https://sei.orgao1.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen2` (`https://sei.orgao2.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen3` (`https://sei.orgao3.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen4` (`https://sei.orgao4.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `ufrj` (`https://teste.sei.tic.ufrj.br/sei`): acessível (`HTTP 301`).
- `go` (`https://seitreinamento.go.gov.br/sei`): acessível (`HTTP 301`).
- `unb` (`https://sei.treinamento.unb.br/sei`): `NOT_RUN` (timeout externo de conexão HTTPS).

## Frentes planejadas

1. **`ies processo concluir` — reabertura programada (`--reabrir-ate`, `--reabrir-dias`, `--reabrir-dias-uteis`)**:
   - Suportar `rdoConcluir=V` ("Concluir e agendar reabertura na unidade") em `frmDesentranharDocumento` (`procedimento_concluir`), incluindo recusa antes de POST na forma `funcao` (SEI 4.0) e validação no `anti-ies` / `iesei`.
2. **`ies processo enviar` — notificação por e-mail (`--notificar-email`) e reabertura programada (`--reabrir-ate`, `--reabrir-dias`, `--reabrir-dias-uteis`)**:
   - Suportar `chkSinEnviarEmailNotificacao=on` (`--notificar-email`) e reabertura programada (`rdoPrazoReaberturaProgramada`, `txtPrazoReaberturaProgramada`, `txtDiasReaberturaProgramada`, `chkSinDiasUteisReaberturaProgramada`, incompatível com `--manter-aberto`) em `frmAtividadeListar` (`procedimento_enviar`).
3. **Validação ao vivo nas instalações de treinamento e liberação em produção**:
   - Exercitar prévia, `--confirmar` único, releitura independente (incluindo verificação da agenda de retornos/reaberturas quando aplicável) e limpeza de processos descartáveis nas instalações alcançáveis (`pen1..pen4`, `ufrj`, `go`), mantendo todas as variantes liberadas em produção em [`origem_de_treinamento.rs`](../../src/origem_de_treinamento.rs).
