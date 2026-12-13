---
type: SEIObservation
title: Avanço e validação ao vivo de blocos e anotações do IES em treinamento para produção (13/12/2026)
description: Plano e registro vivo da ampliação de capacidades em bloco anotar/retirar (--processo em blocos interno e reunião), ciclo de vida e alteração de blocos (reunião/descrição) nas instalações públicas de treinamento e liberação em produção
---

# Avanço de capacidades de blocos do IES — treinamento para produção

Ensaios nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões privadas `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, confirmação única (`--confirmar`, sem retry automático) e releitura independente antes de liberar para produção. Nenhum cookie, senha, `infra_hash` ou URL assinada é registrado.

## Conectividade inicial

- `pen1` (`https://sei.orgao1.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen2` (`https://sei.orgao2.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen3` (`https://sei.orgao3.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen4` (`https://sei.orgao4.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `ufrj` (`https://teste.sei.tic.ufrj.br/sei`): acessível (`HTTP 301`).
- `go` (`https://seitreinamento.go.gov.br/sei`): acessível (`HTTP 301`).
- `unb` (`https://sei.treinamento.unb.br/sei`): `NOT_RUN` (timeout de conexão HTTPS `000`).

## Frentes planejadas

1. **`ies bloco anotar BLOCO (--documento DOC | --processo NUP) --texto TEXTO [--confirmar]`**:
   - Ampliar para blocos `interno` e `reuniao` usando `--processo NUP` (no SEI real observado em `pen1` e `ufrj`, `rel_bloco_protocolo_listar` publica `acaoAlterar('controlador.php?acao=rel_bloco_protocolo_alterar&...&id_documento=<id_procedimento>&...')` e `frmRelBlocoProtocoloCadastro` envia `hdnIdProtocolo=<id_procedimento>`).
2. **`ies bloco retirar BLOCO (--documento DOC | --processo NUP) [--confirmar]`**:
   - Ampliar para blocos `interno` e `reuniao` usando `--processo NUP` (no SEI real observado em `pen1`, `acaoExcluir('<id_procedimento>-<id_bloco>','<NUP>','P')`).
3. **`ies bloco disponibilizar|cancelar-disponibilizacao|devolver|alterar` para blocos de reunião / descrição**:
   - Investigar e suportar blocos de reunião (`--tipo assinatura|reuniao`) em `disponibilizar`, `cancelar-disponibilizacao` e `devolver`, e suporte a `--descricao` e `--tipo` em `ies bloco alterar`.
4. **Validação ao vivo nas instalações de treinamento e liberação em produção**:
   - Exercitar prévia, `--confirmar`, releitura independente e limpeza de dados descartáveis em `pen1`..`pen4`, `ufrj` e `go`.
