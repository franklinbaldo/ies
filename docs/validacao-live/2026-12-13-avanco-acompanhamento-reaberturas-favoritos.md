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

## Resultados observados ao vivo

- **`unb`**: `NOT_RUN` (sonda de conectividade expirou por timeout).
- **Liberação para produção** ([`src/origem_de_treinamento.rs`](../../src/origem_de_treinamento.rs)): promovidas em `aprovada_em_treinamento()` as escritas `Escrita::ProcessoAcompanharAlterar` e `Escrita::ProcessoCancelarReabertura`.

### Frente 1A (`processo acompanhar --alterar`) e Frente 1B (`unidade listar-acompanhamentos`)

- **`pen1`** (processo descartável `043702/2026-25`, id `41`): prévia, alteração de observação, alteração de grupo + observação, no-op, `--deixar --confirmar` e `concluir --confirmar` aprovados.
- **`pen2`**: `unidade listar-acompanhamentos` aprovado; `processo acompanhar --alterar` ficou como `NOT_RUN` naquela bateria por falha `Transporte(Rede)` no login.
- **`pen3`** (processo descartável `98390.000162/2026-43`, id `11`): ciclo completo de `processo acompanhar --alterar` + `--deixar --confirmar` + `concluir --confirmar` aprovado.
- **`pen4`** (processo descartável `98490.000179/2026-72`, id `6`): ciclo completo aprovado; `unidade listar-acompanhamentos --grupo "Teste"` retestado e aprovado após aceitar `<label class="infraLabelTabelaNenhumRegistro">Nenhum registro encontrado.</label>` no estado vazio filtrado.
- **`ufrj`** (processo descartável `99079.901897/2026-91`, id `156`): ciclo completo aprovado.
- **`go`** (processo descartável `202611867000245`, id `241079`): ciclo completo aprovado; `unidade listar-acompanhamentos --pagina 2` retornou itens `51..58` de `58`.

### Frente 2 (`unidade listar-reaberturas` e `processo cancelar-reabertura`)

Ciclo ensaiado nas 6 instalações acessíveis (`concluir --reabrir-dias 5 --confirmar`, `unidade listar-reaberturas --todas`, prévia e confirmação + releitura de `processo cancelar-reabertura`):

- **`pen1`**: processo `043704/2026-14` (id `3`) — aprovado.
- **`pen2`**: processo `98290.000210/2026-21` (id `3`) — aprovado.
- **`pen3`**: processo `98390.000163/2026-98` (id `3`) — aprovado.
- **`pen4`**: processo `98490.000180/2026-05` (id `3`) — aprovado.
- **`ufrj`**: processo `99079.901898/2026-36` (id `24`) — aprovado; `unidade listar-reaberturas --efetivadas` revalidado após aceitar `<label>Nenhum registro encontrado.</label>` sem classe (`total_declarado: 0`).
- **`go`**: processo `202611867000246` (id `137`) — aprovado.

### Frente 3 (`unidade listar-favoritos` e `--todas` em `unidade listar-grupos-email`, `grupo-envio listar`, `bloco listar`)

Todas as leituras acima foram validadas em sessão isolada sem arquivo prévio de índice:

- **`pen1`** (`TESTE`): `listar-favoritos` `25` (`--pagina 1` e `--todas`, `req=2`); `listar-grupos-email` `1` (`--pagina 1` e `--todas`, `req=1`); `grupo-envio listar` `2` (`--pagina 1` e `--todas`, `req=1`); `bloco listar` assinatura `25` (`--pagina 1` e `--todas`, `req=1`), interno `21` (`--todas`, `req=1`), reunião `10` (`--todas`, `req=1`).
- **`pen2`** (`TESTE`): `listar-favoritos` `3` (`--pagina 1` e `--todas`, `req=2`); `listar-grupos-email` `1` (`--pagina 1` e `--todas`, `req=1`); `grupo-envio listar` `5` (`--todas`, `req=1`); `bloco listar` assinatura `7` (`req=1`; primeira tentativa `--todas` teve falha transitória `Rede`, aprovada na repetição com `7` itens e `req=1`), interno `3` (`--todas`, `req=1`), reunião `0` (`--todas`, `req=1`).
- **`pen3`** (`TESTE`): `listar-favoritos` `0` (`--todas`, `req=2`); `listar-grupos-email` `0` (`--todas`, `req=1`); `grupo-envio listar` `3` (`--todas`, `req=1`); `bloco listar` assinatura `7`, interno `2`, reunião `0` (`--todas`, `req=1`).
- **`pen4`** (`TESTE`): `listar-favoritos` `0` (`--todas`, `req=2`); `listar-grupos-email` `0` (`--todas`, `req=1`); `grupo-envio listar` `1` (`--todas`, `req=1`); `bloco listar` assinatura `4`, interno `1`, reunião `1` (`--todas`, `req=1`).
- **`ufrj`** (`PR-P`): `listar-favoritos` `1` (`--todas`, `req=2`); `listar-grupos-email` `0` (`--todas`, `req=1`); `grupo-envio listar` `0` (`--todas`, `req=1`); `bloco listar` assinatura `12`, interno `7`, reunião `1` (`--todas`, `req=1`).
- **`go`** (`CGE/GETEC-18153`): `listar-favoritos` `26` (`--todas`, `req=2`); `listar-grupos-email` `3` (`--todas`, `req=1`); `grupo-envio listar` `2` (`--todas`, `req=1`); `bloco listar` assinatura `34`, interno `33`, reunião `8` (`--todas`, `req=1`).

## Descobertas incorporadas do SEI real

- **Estado vazio de tabela (`divInfraAreaTabela`)**: no SEI 5 (`pen4`), listagens vazias após filtro emitem `<label class="infraLabelTabelaNenhumRegistro">Nenhum registro encontrado.</label>`; no SEI 4 (`ufrj`, `--efetivadas`), o mesmo aviso vem sem classe (`<label>Nenhum registro encontrado.</label>`). Acompanhamentos, reaberturas e favoritos aceitam ambos os padrões.
- **URL em `<script>` no anti-IES** (`crates/anti-ies/src/reaberturas.rs`): URLs geradas dentro de blocos `<script>` (como `acaoExcluir`) não devem sofrer escape HTML de `&` para `&amp;`.

