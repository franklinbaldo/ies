---
type: SEIObservation
title: Avanço de capacidades — Favoritos e Grupos de Favoritos em treinamento para produção (14/12/2026)
description: Planejamento inicial, sondagem nas instalações públicas de treinamento e acompanhamento da implementação vertical de grupo-favorito, favorito e favoritar em processo/documento
---

# Favoritos e Grupos de Favoritos — treinamento para produção (14/12/2026)

Base explícita: `origin/main` (`674d9b1`).

## Sondagem inicial nas instalações de treinamento

| Instalação | URL / Unidade | `protocolo_modelo_listar` | `grupo_protocolo_modelo_listar` | `protocolo_modelo_gerenciar` | Observações |
| --- | --- | --- | --- | --- | --- |
| `pen1` | `TESTE` | `Sim` | `Sim` (`9` grupos) | `Sim` (processo e documento) | SEI 5.0.4 |
| `pen2` | `TESTE` | `Sim` | `Sim` (`3` grupos) | `Sim` | SEI 5.x |
| `pen3` | `TESTE` | `Sim` | `Sim` (`1` grupo) | `Sim` | SEI 5.x |
| `pen4` | `TESTE` | `Sim` | `Sim` (`1` grupo) | `Sim` | SEI 5.x |
| `ufrj` | `PR-P` | `Sim` | `Sim` (`1` grupo) | `Sim` (processo e documento) | SEI 4.1.5 |
| `go` | `CGE/GETEC-18153` | `Sim` | `Sim` (`8` grupos) | `Sim` (processo e documento) | SEI 5.0.3 (atenção ao rate-limit de WAF) |
| `unb` | — | `NOT_RUN` | `NOT_RUN` | `NOT_RUN` | Timeout de conexão externa (`curl 000`) |

## Escopo planejado

1. **Grupos de Favoritos (`ies grupo-favorito` + `ies unidade listar-grupos-favorito`)**:
   - `listar [--pagina N | --todas]` (`grupo_protocolo_modelo_listar`)
   - `criar --nome <NOME> [--confirmar]` (`grupo_protocolo_modelo_cadastrar`)
   - `alterar <ID> --nome <NOME> [--confirmar]` (`grupo_protocolo_modelo_alterar`)
   - `excluir <ID> [--confirmar]` (`grupo_protocolo_modelo_excluir`)
2. **Favoritos (`ies favorito`, `ies processo <NUP> favoritar`, `ies documento <SEI> favoritar`)**:
   - `ies processo <NUP> favoritar [--descricao <TEXTO>] [--grupo <GRUPO>] [--confirmar]` (`protocolo_modelo_gerenciar` -> `protocolo_modelo_cadastrar`)
   - `ies documento <SEI> favoritar [--descricao <TEXTO>] [--grupo <GRUPO>] [--confirmar]` (`protocolo_modelo_gerenciar` -> `protocolo_modelo_cadastrar`)
   - `ies favorito listar [--pagina N | --todas]` (compatível com `ies unidade listar-favoritos`)
   - `ies favorito alterar <ID> [--descricao <TEXTO>] [--grupo <GRUPO> | --sem-grupo] [--confirmar]` (`protocolo_modelo_alterar`)
   - `ies favorito excluir <ID> [--confirmar]` (`protocolo_modelo_excluir`)
3. **Liberação em produção**:
   - Após suíte local (`clippy`, testes unitários e E2E com `anti-ies` + SQLite, matriz de requisições) e validação ao vivo com prévia, confirmação única e releitura independente em todas as instalações alcançáveis, promover as novas variantes de `Escrita` para produção em `src/origem_de_treinamento.rs`.

## Validação ao vivo (concluída em 14/12/2026)

Todas as 6 instalações públicas alcançáveis (`pen1`–`pen4`, `ufrj`, `go`) executaram o ciclo completo pela CLI (`grupo-favorito listar/criar/alterar`, `unidade listar-grupos-favorito`, `processo favoritar`, `documento favoritar`, `favorito listar/alterar/excluir`, `grupo-favorito excluir`) com prévia, `--confirmar`, POST único e releitura independente, sem resíduos após a limpeza. A instalação `unb` permaneceu `NOT_RUN` por timeout de conexão externa.

| Instalação | Unidade | Processo / Doc ensaiados | Contagem de requisições (prévia / confirmação) | Estado final após limpeza | Status |
| --- | --- | --- | --- | --- | --- |
| `pen1` | `TESTE` | `15414.659772/2026-13` / `0012610` | `grupo-favorito`: listar `3`, criar `4`/`8`, alterar `4`/`8`, excluir `3`/`3`; `processo favoritar`: `4`/`9`; `documento favoritar`: `3`/`8`; `favorito`: listar `2`, alterar `3`/`6`, excluir `2`/`5` | Sem itens `IES_FAV_*` (`ok: true`) | `PASS` |
| `pen2` | `TESTE` | `98290.000146/2026-89` / `0002157` | `grupo-favorito`: listar `3`, criar `4`/`8`, alterar `4`/`8`, excluir `3`/`3`; `processo favoritar`: `4`/`9`; `documento favoritar`: `3`/`8`; `favorito`: listar `2`, alterar `3`/`6`, excluir `2`/`5` | Sem itens `IES_FAV_*` (`ok: true`) | `PASS` |
| `pen3` | `TESTE` | `98290.000068/2026-12` / `0000996` | `grupo-favorito`: listar `3`, criar `4`/`8`, alterar `4`/`8`, excluir `3`/`3`; `processo favoritar`: `4`/`9`; `documento favoritar`: `3`/`8`; `favorito`: listar `2`, alterar `3`/`6`, excluir `2`/`5` | Sem itens `IES_FAV_*` (`ok: true`) | `PASS` |
| `pen4` | `TESTE` | `19.16.6288.0000241/2026-29` / `0000832` | `grupo-favorito`: listar `3`, criar `4`/`8`, alterar `4`/`8`, excluir `3`/`3`; `processo favoritar`: `4`/`9`; `documento favoritar`: `3`/`8`; `favorito`: listar `2`, alterar `3`/`6`, excluir `2`/`5` | Sem itens `IES_FAV_*` (`ok: true`) | `PASS` |
| `ufrj` | `PR-P` | `99079.901790/2026-43` / `0003154` | `grupo-favorito`: listar `3`, criar `4`/`8`, alterar `4`/`8`, excluir `3`/`3`; `processo favoritar`: `4`/`9`; `documento favoritar`: `3`/`8`; `favorito`: listar `2`, alterar `3`/`6`, excluir `2`/`5` (`fav1` `75` re-excluído em `5` reqs após erro transitório `Rede` na prévia) | Sem itens `IES_FAV_*` (`1` grupo e `1` favorito originais preservados) | `PASS` |
| `go` | `CGE/GETEC-18153` | `202600005006353` / `8447308` | `grupo-favorito`: listar `3`, criar `4`/`8`, alterar `4`/`8`, excluir `3`/`3`; `processo favoritar`: `4`/`9`; `documento favoritar`: `3`/`8`; `favorito`: listar `2`, alterar `3`/`6`, excluir `2`/`5` | Sem itens `IES_FAV_*` (`ok: true`) | `PASS` |
| `unb` | — | — | — | — | `NOT_RUN` |

Observações confirmadas ao vivo em SEI 4.1.5 (`ufrj`) e SEI 5.0.x (`pen1`–`pen4`, `go`):
- `GET protocolo_modelo_gerenciar` retorna `302 Location: controlador.php?acao=protocolo_modelo_cadastrar&...`, que entrega o formulário `frmProtocoloModeloCadastro` com `hdnInfraTipoPagina=2` (sem link `lnkInfraUnidade`), diferente do modo alteração `protocolo_modelo_alterar` (`tipo_pagina=1`).

## Promoção para produção

Promovidas as 7 variantes em [`src/origem_de_treinamento.rs`](../../src/origem_de_treinamento.rs): `GrupoFavoritoCriar`, `GrupoFavoritoAlterar`, `GrupoFavoritoExcluir`, `ProcessoFavoritar`, `DocumentoFavoritar`, `FavoritoAlterar` e `FavoritoExcluir`. Diretório temporário `/tmp/ies-probe` removido após a validação.

