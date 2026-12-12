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

## Lote 2A — Exclusão de processo (`processo excluir`)

Ciclo `processo criar` -> `processo excluir` (prévia + `--confirmar`) -> releitura independente (`IES_SEM_INDICE=1 ies processo <NUP>`) confirmando ausência nas 6 instalações alcançáveis (zero resíduo):

| Instalação | Unidade | NUP descartável (`id_procedimento`) | `processo excluir --confirmar` | Releitura independente |
| --- | --- | --- | --- | --- |
| `pen1` | `TESTE` | `043550/2026-61` (`17285`) | **PASS** (6 req) | `PesquisaRapidaSemUrlDeTrabalho` |
| `pen2` | `TESTE` | `98290.000161/2026-27` (`3488`) | **PASS** (6 req) | `PesquisaRapidaSemUrlDeTrabalho` |
| `pen3` | `TESTE` | `98390.000113/2026-19` (`1673`) | **PASS** (6 req) | `PesquisaRapidaSemUrlDeTrabalho` |
| `pen4` | `TESTE` | `98490.000132/2026-17` (`1503`) | **PASS** (6 req) | `PesquisaRapidaSemUrlDeTrabalho` |
| `ufrj` | `PR-P` | `99079.901839/2026-68` (`5290`) | **PASS** (6 req) | `PesquisaRapidaSemUrlDeTrabalho` |
| `go` | `CGE/GETEC-18153` | `202611867000175` (`8462790`) | **PASS** (6 req) | `PesquisaRapidaSemUrlDeTrabalho` |
| `unb` | — | — | `NOT_RUN` (rede) | `NOT_RUN` (rede) |

### Achado corrigido no SEI real (Lote 2A)

1. `processo excluir` e `documento excluir` (`src/tela_html/javascript/confirmacao_exclusao.rs`, `src/arvore_processo/excluir.rs`, `src/documento_excluir/confirmacao.rs`): no SEI `5.0.4` ao vivo (`pen1`), `excluirProcesso()` passou a viver em `js/arvore_visualizar.js` e a tela `arvore_visualizar` publica a URL assinada em `var linkExcluirProcesso = 'controlador.php?...';` (e `var linkExcluirDocumento = 'controlador.php?...';` no nó documental) dentro de `<script>` inline com wrapper CDATA, em vez de inline `function excluirProcesso(){ if (confirm(...)){ location.href = '...'; } }`. Adicionado `variaveis_ativas_inline` mantendo a forma SEI 4.0 para o acervo histórico.

Com os 6 ensaios aprovados sem resíduo, `Escrita::ProcessoExcluir` foi promovida a `aprovada_em_treinamento() == true`.
