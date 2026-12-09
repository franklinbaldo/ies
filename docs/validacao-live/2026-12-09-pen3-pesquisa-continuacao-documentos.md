---
type: SEIObservation
title: Continuação de pesquisa de documentos no PEN3
description: Ensaio autorizado de reaproveitamento da oferta de paginação, com interleaving de consultas e comparação em memória
---

# Continuação de pesquisa de documentos no PEN3

Ensaio autorizado, sem login, com a sessão local do perfil de treinamento e
índice privado separado. O binário foi compilado do código que já incluía
`--continuar`. A comparação foi feita em memória; nenhum NUP, critério literal,
cookie, URL assinada ou corpo foi registrado.

## Resultado observado

| Etapa | Requisições HTTP |
| --- | ---: |
| Pesquisa A, página 1 | 3 |
| Pesquisa B intercalada, página 1 | 3 |
| A, página seguinte pelo formulário publicado | 1 POST |
| A, página seguinte novamente após B | 1 POST |

Na página seguinte, o resultado, a faixa e o total coincidiram com a pesquisa
completa repetida. Os critérios comparados foram iguais e a geração da sessão
permaneceu igual. A repetição depois da consulta B também usou a oferta de A.
Esta evidência
cobre pesquisa de documentos no PEN3 e a ordem observada nesse ensaio; não prova
independência de estado do servidor entre consultas subsequentes nem cobre
pesquisa de processos.
