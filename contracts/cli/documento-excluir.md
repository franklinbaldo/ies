---
type: CommandContract
title: Prévia de exclusão irreversível de documento
operation: documento.excluir
command: ies documento --processo NUP excluir DOC [--confirmar]
effect: write
implementation: partial
---

# Excluir documento

A prévia abre a árvore do processo, identifica o número SEI pedido e
exige a oferta única `excluirDocumento()` no próprio nó documental.
Não executa o GET mutador. `--confirmar` ainda recusa antes da sessão.

A [cassette UnB](../../cassettes/unb/documento-criar-corpo-unb--8d351fe9cbfd.md)
registra uma ação HTTP `documento_excluir`. O oráculo Todos
[`ciclo.py`](https://github.com/franklinbaldo/todos/blob/caabe699bcf13b61b12dc5863638c8d90c0155c1/src/todos/ciclo.py)
deriva a URL da função da tela do nó e relê a árvore. A próxima
fatia deve conferir ambos os IDs, executar um GET mutador único e
comprovar a ausência do documento na árvore fresca, sem repetir o envio.
O replay original da UnB conferiu a oferta no documento.
Ensaio da CLI em treinamento `NOT_RUN`.
[Replay da UnB](https://github.com/franklinbaldo/ies/actions/runs/47890661123)
