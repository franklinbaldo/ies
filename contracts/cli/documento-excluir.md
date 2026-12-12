---
type: CommandContract
title: Exclusão irreversível de documento
operation: documento.excluir
command: ies documento --processo NUP excluir DOC [--confirmar]
effect: write
implementation: complete
---

# Excluir documento

A prévia abre a árvore do processo, identifica o número SEI pedido e
exige a oferta única `excluirDocumento()` no próprio nó documental.
Com `--confirmar` em origem de treinamento ou na bancada, a CLI lê a
função de confirmação ativa, verifica os dois IDs e o contexto e envia
um GET. A releitura precisa confirmar uma árvore completa sem o documento.
Se o trabalho já conferiu a unidade e publicou uma URL assinada da árvore
do processo, a CLI pode reler essa URL. Se o efeito ficar incerto,
confira antes de repetir o comando.

A [cassette UnB](../../cassettes/unb/documento-criar-corpo-unb--8d351fe9cbfd.md)
registra a oferta, o GET de exclusão e uma releitura independente.
A bancada modela um documento interno criado na sessão e suas versões.
Ensaio da CLI em treinamento `NOT_RUN`.
[Replay da UnB](https://github.com/franklinbaldo/ies/actions/runs/47898345481)
