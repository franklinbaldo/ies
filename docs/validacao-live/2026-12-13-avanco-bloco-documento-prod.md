---
type: SEIObservation
title: Avanço de capacidades do IES em blocos e documentos para produção (13/12/2026)
description: Plano e registro vivo da investigação, implementação e validação ao vivo nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb conforme disponibilidade) para ampliar operações de blocos e documentos e liberar uso em produção
---

# Avanço de capacidades do IES — treinamento para produção (13/12/2026)

Ensaios realizados nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões privadas `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, no máximo um envio mutador por `--confirmar` (sem retry automático) e releitura independente antes da liberação para produção. Nenhum cookie, senha, `infra_hash` ou URL assinada é gravado no repositório.

## Conectividade inicial das instalações

- `pen1` (`https://sei.orgao1.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen2` (`https://sei.orgao2.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen3` (`https://sei.orgao3.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen4` (`https://sei.orgao4.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `ufrj` (`https://teste.sei.tic.ufrj.br/sei`): acessível (`HTTP 301`).
- `go` (`https://seitreinamento.go.gov.br/sei`): acessível (`HTTP 301`).
- `unb` (`https://sei.treinamento.unb.br/sei`): `NOT_RUN` (timeout externo de conexão HTTPS `000ERR`).

## Frentes planejadas

1. **Alteração completa de blocos (`ies bloco alterar`)**:
   - Investigar nas instalações reais de treinamento a oferta de alteração em blocos de assinatura, reunião e internos (`--tipo assinatura|interno|reuniao`), alteração de descrição (`--descricao`), acréscimo repetível e remoção de unidades de destino (`--para`, `--remover-para`), implementando e validando em treinamento e liberando para produção.
2. **Inclusão em lote de documentos com vinculação direta a bloco (`ies documento incluir --bloco`) e metadados oferecidos**:
   - Investigar os controles servidos em `frmDocumentoGeracaoMultiplo` nas instalações de treinamento (ex.: `selBloco`) e habilitar as opções oferecidas pelo SEI real com prévia, confirmação única e releitura independente.
3. **Alteração cadastral estendida de documentos (`ies documento alterar --numero` / `--data`)**:
   - Investigar os controles editáveis em `frmDocumentoCadastro` (`documento_alterar` e `documento_alterar_recebido`) nas instalações de treinamento (como `txtNumero` e `txtDataElaboracao`), implementando prévia, confirmação única e releitura independente em produção.
4. **Validação ao vivo nas instalações de treinamento e liberação para produção**:
   - Exercitar prévia, `--confirmar` único, releitura independente e limpeza de dados descartáveis em `pen1..pen4`, `ufrj` e `go`, mantendo uso liberado em produção.
