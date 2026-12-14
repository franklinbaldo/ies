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

## Validação ao vivo (a preencher durante os ensaios)

_Em andamento._
