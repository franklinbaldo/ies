---
type: SEIObservation
title: Avanço de capacidades do IES — busca integral, destinos e duplicação em treinamento para produção (13/12/2026)
description: Plano e registro vivo da investigação, implementação em IES/anti-IES e validação ao vivo nas instalações públicas de treinamento alcançáveis para uso em produção
---

# Avanço de capacidades do IES — treinamento para produção (13/12/2026)

Ensaios nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)),
com arquivos privados `0700`/`0600` fora do repositório, prévia explícita antes de cada escrita,
no máximo um envio mutador por `--confirmar` (sem retry automático) e releitura independente antes da
liberação para produção. Nenhum cookie, senha, `infra_hash` ou URL assinada é registrado no repositório.

## Base de partida

- Commit base em `origin/main`: `a023ff2`
- Escopo inicial planejado (sujeito ao que as sondas nas instalações reais revelarem):
  1. Paginação integral (`--todas`) em `ies processo buscar` e `ies documento buscar`.
  2. Paginação integral (`--todas`) em `ies unidade listar-destinos`.
  3. Expansão de `ies processo duplicar` (`--com-relacionados` / `--interessado`, conforme controles reais de `frmProcedimentoDuplicar`) e eventuais lacunas observadas nos formulários de treinamento (`pen1..pen4`, `ufrj`, `go`; `unb` `NOT_RUN` se inacessível).
  4. Testes unitários, E2E `IES <-> anti-IES <-> SQLite`, contratos, matriz de requisições e ensaio ao vivo em treinamento, mantendo todas as escritas liberadas para uso em produção.
