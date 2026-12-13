---
type: SEIObservation
title: Avanço de capacidades do IES em treinamento para produção (13/12/2026)
description: Plano e registro vivo da investigação, implementação e validação ao vivo nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb NOT_RUN por timeout de rede) para habilitar novas capacidades da CLI em produção
---

# Avanço de capacidades do IES — treinamento para produção (13/12/2026)

Ensaios nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões privadas `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, no máximo um envio mutador por `--confirmar` (sem retry automático) e releitura independente do efeito antes de liberar uso em produção. Nenhum cookie, senha, `infra_hash` ou URL assinada é gravado no repositório.

## Conectividade inicial das instalações

- `pen1` (`https://sei.orgao1.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 302`).
- `pen2` (`https://sei.orgao2.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 302`).
- `pen3` (`https://sei.orgao3.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 302`).
- `pen4` (`https://sei.orgao4.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 302`).
- `ufrj` (`https://teste.sei.tic.ufrj.br/sei`): acessível (`HTTP 302`).
- `go` (`https://seitreinamento.go.gov.br/sei`): acessível (`HTTP 302`).
- `unb` (`https://sei.treinamento.unb.br/sei`): `NOT_RUN` (timeout externo de conexão HTTPS `HTTP 000`).

## Frentes planejadas

1. **Acesso externo parcial (`ies processo liberar-acesso-externo --documento NUMERO ...`)**:
   - Implementado suporte a `rdoTipo=P` e `hdnProtocolos` via lupa `acesso_externo_protocolo_selecionar` (`protocolos.rs`), migração `0095_acesso_externo_parcial.sql` (`sim_processo_acesso_externo_documento`), simulador `anti-ies`/`iesei` e testes E2E sintéticos.
   - Achados empíricos ao vivo no SEI 4.1/5.0:
     - Documentos internos não assinados não são listados em `acesso_externo_protocolo_selecionar`; quando 0 protocolos são selecionáveis, o SEI omite `<table>` e publica `hdnInfraNroItens=0` (tratado como `DocumentoNaoOferecidoParaAcessoExterno`).
     - Na tabela de gerenciamento (`acesso_externo_gerenciar`), a coluna `Visualização` registra apenas a data/hora da primeira abertura externa (vazia após a criação), tanto no modo integral quanto no parcial.
2. **Correspondência eletrônica com anexos e múltiplos destinatários (`ies processo enviar-email` e `ies documento enviar-email`)**:
   - Investigar `frmEmail` (`selDocumentos`, `hdnDocumentos`, `hdnDestinatario`, grupos de e-mail) para permitir anexar documentos do processo e informar múltiplos destinatários sem perder compatibilidade com o modo atual.
3. **Ciclo completo de blocos (`ies bloco`)**:
   - Investigar e habilitar operações pendentes no SEI real para blocos internos, de reunião e de assinatura (`retirar --processo`, `anotar --processo`, `reabrir --tipo`, `disponibilizar`/`cancelar-disponibilizacao`/`devolver` em reunião, alteração de descrição/destinos e assinatura via bloco, conforme oferta real observada nas instalações).
4. **Validação ao vivo nas instalações de treinamento e liberação para produção**:
   - Exercitar prévia, `--confirmar` único, releitura independente e limpeza de dados descartáveis nas instalações alcançáveis (`pen1..pen4`, `ufrj`, `go`), mantendo uso liberado em produção.

## Frente 1 — Acesso externo parcial ao vivo (`--documento`)

| Instalação | Processo / Documento | Prévia (`--documento`) | Confirmação + releitura | Limpeza (`cancelar-acesso-externo` + `concluir`) |
| --- | --- | --- | --- | --- |
| `pen1` | `043615/2026-78` / `0012723` | **PASS** (4 reqs) | **PASS** (`id=20`, 6 reqs) | **PASS** (`id=20` cancelado, processo concluído) |
| `pen2` | `98290.000192/2026-88` / `0002232` | **PASS** (6 reqs) | `BloqueioDeSegurancaDaInstalacao` (WAF Cloudflare `HTTP 403` no POST) | **PASS** (processo concluído) |
| `pen3` | `98390.000139/2026-59` / `0001125` | **PASS** (4 reqs) | **PASS** (`id=11`, 6 reqs) | **PASS** (`id=11` cancelado, processo concluído) |
| `pen4` | `98490.000159/2026-00` / `0000981` | **PASS** (4 reqs) | **PASS** (`id=4`, 6 reqs) | **PASS** (`id=4` cancelado, processo concluído) |
| `ufrj` | `99079.901870/2026-07` / `0003262` | **PASS** (4 reqs) | **PASS** (`id=96`, 6 reqs) | **PASS** (`id=96` cancelado, processo concluído) |
| `go` | `202611867000216` / `8449050` | `DocumentoNaoOferecidoParaAcessoExterno` (conta sem cargo de assinatura e sem tipo externo testado) | — | **PASS** (processo concluído) |
| `unb` | — | `NOT_RUN` (timeout de rede) | `NOT_RUN` | — |
