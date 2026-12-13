---
type: SEIObservation
title: Avanço de capacidades — acompanhamento alterar, reaberturas programadas, favoritos e paginação em treinamento para produção (13/12/2026)
description: Acompanhamento da investigação, implementação vertical IES/anti-IES/iesei, validação ao vivo nas instalações públicas de treinamento e liberação para produção
---

# Avanço de capacidades do IES — 13/12/2026

PR de acompanhamento para investigação, implementação vertical (IES + `iesei` + `anti-ies`), validação ao vivo nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)) e liberação para produção.

## Frentes planejadas

1. **`ies processo acompanhar --alterar`** (`acompanhamento_alterar`) e **`ies unidade listar-acompanhamentos [--pagina N | --todas] [--grupo GRUPO]`**:
   - Permitir alteração de observação/grupo em acompanhamento existente com prévia, confirmação única (`--confirmar`) e releitura independente.
   - Expor paginação (`--pagina N | --todas`) e filtro por grupo (`--grupo`) em `ies unidade listar-acompanhamentos`.
2. **`ies unidade listar-reaberturas [--pagina N | --todas] [--efetivadas]`** e cancelamento/alteração de reabertura programada (`reabertura_programada_listar` / `reabertura_programada_excluir`):
   - Complementar `processo concluir --reabrir-*` e `processo enviar --reabrir-*` com listagem e gerenciamento verificados.
3. **`ies unidade listar-favoritos [--pagina N | --todas]`** (`protocolo_modelo_listar`) e paginação `--todas` em **`unidade listar-grupos-email`**, **`grupo-envio listar`** e **`bloco listar`**:
   - Descobrir modelos favoritos da unidade e completar paginação nas listagens remanescentes.
4. **Validação ao vivo e produção**:
   - Ensaiar cada capacidade em `pen1`..`pen4`, `ufrj` e `go` (`unb` `NOT_RUN` se inacessível), com limpeza de dados descartáveis e liberação em [`src/origem_de_treinamento.rs`](../../src/origem_de_treinamento.rs).
