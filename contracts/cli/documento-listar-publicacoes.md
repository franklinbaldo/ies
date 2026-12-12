---
type: Contract
title: Listar publicações de um documento
description: Leitura autenticada da lista de publicações publicada na barra do documento
---

# Listar publicações de um documento

Use `ies documento listar-publicacoes DOC` com uma sessão SEI configurada.
A CLI localiza o número SEI na árvore e lê o link `publicacao_listar`
publicado na barra do documento. Confere os IDs do documento e do
processo no link e no formulário retornado.

A saída `--json` informa número SEI, processo, total, requisições e
publicações. A lista contém `id` (quando publicado na caixa de seleção da linha),
tipo, veículo, data, motivo, imprensa nacional
e resumo. A CLI verifica se o total anunciado corresponde às linhas
disponíveis e se cada linha pertence ao documento pedido. A interface
atendida segue o formato observado na UFRJ.

A [cassette da UFRJ](../../cassettes/ufrj/documento-listar-publicacoes-ufrj--766527cd2023.md)
preserva a árvore com a oferta e o GET da lista com um registro. O replay
usa os leitores de produção para conferir a oferta, as identidades e a lista.
