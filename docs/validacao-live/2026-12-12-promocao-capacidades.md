---
type: SEIObservation
title: Validação ao vivo e promoção de capacidades nas instalações de treinamento (12/12/2026)
description: Ensaios ao vivo em pen1, pen2, pen3, pen4, ufrj e go (unb em NOT_RUN por timeout de rede), corrigindo divergências do SEI real e promovendo escritas verificadas para produção
---

# Validação ao vivo — promoção de capacidades (12/12/2026)

Ensaios realizados nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), em sessões `0700` com arquivos `0600` fora do repositório: prévia explícita antes de cada escrita, no máximo um envio mutador com `--confirmar` (sem retry automático) e releitura independente antes da promoção em [src/origem_de_treinamento.rs](../../src/origem_de_treinamento.rs). Nenhum cookie, URL assinada, `infra_hash` ou credencial foi gravado ou publicado.

## Disponibilidade de `unb`

- `https://sei.treinamento.unb.br/sei`: **`NOT_RUN`** por falha externa de rede (`Transporte(Rede)` / timeout no acesso HTTPS), registrada conforme [src/origem_de_treinamento.rs](../../src/origem_de_treinamento.rs).

## Lote 1 — Catálogos de unidade (`grupo-acompanhamento`, `grupo-email`, `texto-padrao`)

Ciclo completo `criar` -> `alterar` -> `excluir` (sem resíduo) nas 6 instalações alcançáveis:

| Instalação | Unidade | `grupo-acompanhamento` (`criar`/`alterar`/`excluir`) | `grupo-email` (`criar`/`alterar`/`excluir`) | `texto-padrao` (`criar`/`alterar`/`excluir`) |
| --- | --- | --- | --- | --- |
| `pen1` | `TESTE` | **PASS** (id `9`) | **PASS** (id `7`) | **PASS** (id `9`; `8` da rodada inicial excluído) |
| `pen2` | `TESTE` | **PASS** (id `3`) | **PASS** (id `2`) | **PASS** (id `5`) |
| `pen3` | `TESTE` | **PASS** (id `6`) | **PASS** (id `3`) | **PASS** (id `9`) |
| `pen4` | `TESTE` | **PASS** (id `3`) | **PASS** (id `2`) | **PASS** (id `10`) |
| `ufrj` | `PR-P` | **PASS** (id `56`) | **PASS** (id `15`) | **PASS** (id `166`) |
| `go` | `CGE/GETEC-18153` | **PASS** (id `11157`) | **PASS** (id `2235`) | **PASS** (id `100516`) |
| `unb` | — | `NOT_RUN` (rede) | `NOT_RUN` (rede) | `NOT_RUN` (rede) |

### Achado corrigido no SEI real (Lote 1)

1. `texto-padrao criar` / `alterar` (`src/unidade_textos_padrao/criacao.rs`, `conferir_releitura`): ao enviar arquivo HTML com `\n` final (`<p>Modelo de ensaio IES</p>\n`), o SEI real (`pen1`, `id: 8`) gravou e devolveu `<p>Modelo de ensaio IES</p>` (removendo espaços/quebras nas extremidades). A comparação passou a normalizar `\r\n`/`\r` e comparar com `.trim()` nos dois lados.

Com as 9 operações validadas nas 6 instalações alcançáveis, `GrupoAcompanhamentoCriar`, `GrupoAcompanhamentoAlterar`, `GrupoAcompanhamentoExcluir`, `GrupoEmailCriar`, `GrupoEmailAlterar`, `GrupoEmailExcluir`, `TextoPadraoCriar`, `TextoPadraoAlterar` e `TextoPadraoExcluir` foram promovidas a `aprovada_em_treinamento() == true`.
