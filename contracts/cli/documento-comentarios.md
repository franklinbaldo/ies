---
type: Contract
title: Listar comentários de um documento
description: Leitura da lista de comentários publicada no nó documental da árvore
---

# Listar comentários de um documento

Use `ies documento comentarios DOC` para consultar a lista publicada
na barra do documento. A CLI localiza o documento pelo número SEI na
árvore e usa o link `comentario_listar` do nó correspondente.
O formulário retornado deve confirmar o processo e a relação
`id_rel_protocolo_protocolo` publicados pelo link, além da visão de
protocolo `A`.

A lista de `ies processo comentarios NUP` vem da raiz do processo.
A CLI recusa uma lista processual ao consultar o documento. A saída
`--json` informa documento, processo, total, requisições e comentários.

A [cassette UFRJ](../../cassettes/ufrj/comentarios-ciclo-ufrj--6a443c99186b.md)
registra um comentário documental e um processual no mesmo processo.
O replay confere a oferta da árvore e as duas respostas. Um
redirecionamento durante a leitura documental resulta em erro.
