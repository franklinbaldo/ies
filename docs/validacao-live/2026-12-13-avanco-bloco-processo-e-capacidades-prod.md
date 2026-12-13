---
type: SEIObservation
title: Avanço e validação ao vivo de capacidades do IES em treinamento para produção (13/12/2026 — bloco incluir processo e ampliações)
description: Registro vivo da investigação, implementação em IES/anti-IES e validação ao vivo nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb NOT_RUN se inacessível) para habilitar novas capacidades em produção
---

# Avanço de capacidades do IES — treinamento para produção (13/12/2026)

Ensaios nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões privadas `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, no máximo um envio mutador por `--confirmar` (sem retry automático) e releitura independente antes da liberação para produção. Nenhum cookie, senha, `infra_hash` ou URL assinada é gravado no repositório.

## Conectividade inicial

- `pen1` (`https://sei.orgao1.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen2` (`https://sei.orgao2.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen3` (`https://sei.orgao3.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen4` (`https://sei.orgao4.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `ufrj` (`https://teste.sei.tic.ufrj.br/sei`): acessível (`HTTP 301`).
- `go` (`https://seitreinamento.go.gov.br/sei`): acessível (`HTTP 301`).
- `unb` (`https://sei.treinamento.unb.br/sei`): `NOT_RUN` (timeout de conexão HTTPS `HTTP 000`).

## Frentes planejadas

1. **`ies bloco incluir BLOCO --processo NUP [--confirmar]` (em blocos `interno` e `reuniao`)**:
   - Investigar as telas reais (`procedimento_visualizar` / `arvore_visualizar`, `bloco_selecionar_processo`, `rel_bloco_protocolo_cadastrar`) nas instalações de treinamento (`pen1..pen4`, `ufrj`, `go`), eliminar o bloqueio `InclusaoDeProcessoIndisponivel`, alinhar IES, `anti-ies` e contratos, validar ao vivo prévia, confirmação e releitura, e liberar uso em produção.
2. **`ies bloco alterar` (`--descricao`, `--retirar-para`, `--tipo`)**:
   - Investigar `frmBlocoCadastro` nos tipos `assinatura`, `interno` e `reuniao` nas instalações de treinamento, implementar alterações de descrição, destino e remoção de destino, validar ao vivo e liberar uso em produção.
3. **Outras capacidades pendentes observadas no SEI real**:
   - Avaliar `ies processo sobrestar --vincular` (`rdoSobrestar=V`), `ies documento incluir` (`--bloco`, `--observacao`, `--numero`, `--nome-arvore`), `ies cadastro` (`listar-tipos-documento`, `listar-hipoteses-legais`) e combinações cadastrais em `processo alterar`, implementando e validando ao vivo as fatias compatíveis com o SEI real.
