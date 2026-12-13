---
type: SEIObservation
title: Avanço e validação ao vivo de processo anotar/relacionar, documento alterar e bloco listar para produção (13/12/2026)
description: Frente de investigação, implementação em IES/anti-IES/iesei e validação ao vivo nas instalações públicas de treinamento alcançáveis para liberar novas capacidades em produção
---

# Avanço de capacidades do IES — treinamento para produção (13/12/2026)

Frente iniciada sobre `origin/main` (`ab0348e`) para investigar, implementar e validar ao vivo capacidades da CLI do IES nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), com prévia explícita antes de cada escrita, confirmação única (`--confirmar`, sem retry automático), releitura independente e limpeza dos dados descartáveis antes da liberação em produção.

## Conectividade inicial das instalações

- `pen1` (`https://sei.orgao1.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 302`).
- `pen2` (`https://sei.orgao2.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 302`).
- `pen3` (`https://sei.orgao3.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 302`).
- `pen4` (`https://sei.orgao4.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 302`).
- `ufrj` (`https://teste.sei.tic.ufrj.br/sei`): acessível (`HTTP 302`).
- `go` (`https://seitreinamento.go.gov.br/sei`): acessível (`HTTP 302`).
- `unb` (`https://sei.treinamento.unb.br/sei`): `NOT_RUN` (timeout de conexão HTTPS nesta rede).

## Resultados da validação ao vivo (13/12/2026)

| Instalação | `processo anotar` (`--prioridade`/`--alterar`) | `processo relacionar` (listagem sem `--com`) | `documento alterar` (`--numero`/`--data`, interno + externo) | `bloco listar` (`--estado`/`--grupo`/`--palavras`/`--todas`) | Status |
| --- | --- | --- | --- | --- | --- |
| `pen1` | PASS | PASS | PASS (interno bloqueado antes do POST com `NumeroSemEdicao`; externo via `documento_alterar_recebido` editado, relido e limpo) | PASS (`bloco criar`, filtro, `--todas`, limpeza) | **PASS** |
| `pen2` | PASS | PASS | PASS (interno + externo) | PASS (`bloco criar`, filtro, `--todas`, limpeza) | **PASS** |
| `pen3` | PASS | PASS | PASS (interno + externo) | PASS (`bloco criar`, filtro, `--todas`, limpeza) | **PASS** |
| `pen4` | PASS | PASS | PASS (interno + externo) | PASS (`bloco criar`, filtro, `--todas`, limpeza) | **PASS** |
| `ufrj` | PASS | PASS | PASS (interno + externo em PDF) | PASS (`--grupo Todos`, `--estado`, `--palavras`, `--todas` sobre blocos existentes da unidade `PR-P`) | **PASS** |
| `go` | PASS | PASS | PASS (interno + externo em PDF) | PASS (`--grupo Todos`, `--estado`, `--palavras`, `--todas` sobre blocos existentes da unidade `CGE/GETEC-18153`) | **PASS** |
| `unb` | `NOT_RUN` | `NOT_RUN` | `NOT_RUN` | `NOT_RUN` | `NOT_RUN` |

### Achados de protocolo confirmados ao vivo

1. **Prioridade de anotação (`frmAnotacaoCadastro`)**: `chkSinPrioridade` alterna e persiste corretamente junto a `--texto`, `--sem-prioridade` e `--alterar`, sem perda do texto existente quando apenas a prioridade é alterada.
2. **Listagem de relacionamentos (`frmProcedimentoListarRelacionamentos`)**: consultar `ies processo relacionar NUP` sem `--com` lê `tblProtocolosRelacionados` em GET sem disparar POSTs mutadores.
3. **Número e data em documentos (`documento_alterar` vs `documento_alterar_recebido`)**:
   - Documentos internos com numeração automática ocultam `#divSerieDataElaboracao` / `#txtNumero` via `display:none` e rejeitam alteração de número no servidor (`"Não é possível alterar o número do documento."`); a CLI valida a visibilidade CSS antes do POST e devolve `NumeroSemEdicao`/`DataSemEdicao`.
   - Documentos externos (`incluir-externo` -> `documento_alterar_recebido`) expõem `#txtNumero` e `#txtDataElaboracao` visíveis e aceitam prévia, confirmação, releitura independente via `documento --com-propriedades`, detecção de no-op (`sem_alteracao`) e limpeza (`--numero ""`).
4. **Filtros persistentes de blocos (`frmBlocoLista`)**: em instalações com filtro prévio salvo na sessão (`ufrj` e `go`), `ies bloco listar` com `--grupo Todos`, `--estado`, `--palavras` e `--todas` localiza todos os blocos correspondentes e restaura o filtro anterior da sessão ao final da consulta.

## Liberação em produção e higiene

- Todas as operações de escrita validadas nas instalações de treinamento seguem habilitadas para uso em produção em `src/origem_de_treinamento.rs` (`aprovada_em_treinamento()`).
- Todos os processos descartáveis e blocos temporários criados nos ensaios foram concluídos/excluídos ao final de cada rodada.
- Nenhuma credencial, cookie, `infra_hash` ou URL assinada foi gravada no repositório.

