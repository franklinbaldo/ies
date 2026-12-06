---
type: SEIObservation
title: Filtro por marcador e segunda página no SEI de treinamento de Goiás
description: Corpos dos POSTs de aplicação, paginação e restauração do filtro
---

# Filtro por marcador e segunda página em Goiás

Em 2026-12-06, o navegador abriu a visão por marcadores de uma unidade
de treinamento de Goiás. O filtro anterior estava vazio. Um marcador
com 186 processos recebidos oferecia 19 páginas. A sessão aplicou o
filtro, abriu a página 2, restaurou o filtro anterior e conferiu a
restauração em um GET independente.

| Etapa | Tipo de filtro na URL | Corpo de `procedimento_controlar` | Resultado |
| --- | --- | --- | --- |
| Aplicar | Ausente | 590 bytes, 18 campos | HTTP 200, caixa filtrada |
| Paginar | Vazio | 866 bytes, 27 campos | HTTP 200, página 2, faixa 11–20, dez linhas |
| Restaurar | `M` | 862 bytes, 27 campos | HTTP 200, visão por marcadores |
| Reler | `M` | GET sem corpo | HTTP 200, filtro vazio |

Para abrir a página 2, o navegador enviou
`hdnRecebidosPaginaAtual=1` e manteve os seletores superior e inferior
em `0`. O POST de restauração usou o formulário da página filtrada.
Enviou os seletores, preservou o índice atual `1` e esvaziou o campo
do marcador. O GET final usou a mesma URL publicada para entrar na
visão por marcadores.

O registro privado `marcador-posts-pagina2-releitura.json` fica em
`IES/capturas/2026-12-06-go-marcador`.

| Conteúdo | SHA-256 |
| --- | --- |
| Registro | `a6085932468fca1f5962b58008946b5a729c9fa8737990386dba50167d8585a8` |
| Corpo da aplicação | `e9d18022288986769374e7520c86b8a3d3f24b5ab22868f744ce0a81d51691b4` |
| Corpo da paginação | `a1e1b4f2a3b0ca63efc09724778a108303c1cc50e3f9efca598fe829ce22ede0` |
| Corpo da restauração | `a17e9e515388a89d6dc8bd1500fb22b6234977e1083317cf1476a2a10e46c3a1` |

## Ensaio da CLI

O binário Windows de `abc81355e4e003d5d08bd51831ba2e1f3df8dbb6`
executou `ies --json marcador listar-processos --id ID --categoria
recebidos --pagina 2` na mesma unidade. A saída confirmou a segunda
página de recebidos, a faixa 11–20, dez linhas de 186 no total e
zero gerados. O GET de conferência confirmou a restauração do filtro.
O código da CLI desse binário coincide com o da PR #1015.

A bancada compara os três corpos com a gravação usando valores
sintéticos para campos transitórios. Também verifica a ordem dos
campos, a faixa devolvida pela paginação e a restauração no SQLite.
[PR #1015](https://github.com/franklinbaldo/ies/pull/1015) ·
[Build Windows](https://github.com/franklinbaldo/ies/actions/runs/47714025281) ·
[Replays de Goiás e da UnB](https://github.com/franklinbaldo/ies/actions/runs/47714504509)
