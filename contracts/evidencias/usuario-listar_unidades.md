---
type: OperationEvidence
title: usuario.listar_unidades
operation: usuario.listar_unidades
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: false
ies_implemented: true
upstream_steps: 22
unresolved_steps: 0
---

# usuario.listar_unidades

`ies usuario listar-unidades` consulta as permissões da sessão em dois
GETs e preserva a unidade ativa. O replay conferiu a lista na UnB, na
UFRJ e em Goiás. Ensaio da CLI em treinamento `NOT_RUN`.
[Contrato](../cli/usuario-listar-unidades.md) ·
[Replay das três instalações](https://github.com/franklinbaldo/ies/actions/runs/47846883513).

Os estados abaixo pertencem ao Todos, não são vereditos do IES.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `marcador-listar-estados-unb#1` → [marcador-listar-estados-unb--c47ad7e28f89.md](../../cassettes/unb/marcador-listar-estados-unb--c47ad7e28f89.md)
- `unidade-troca-e-volta-unb#1,2,3,4,6` → [unidade-troca-e-volta-unb--c834c505aee4.md](../../cassettes/unb/unidade-troca-e-volta-unb--c834c505aee4.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `marcador-listar-estados-pen1#1` → [marcador-listar-estados-pen1--8358611b6263.md](../../cassettes/pen1/marcador-listar-estados-pen1--8358611b6263.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `marcador-listar-estados-pen2#1` → [marcador-listar-estados-pen2--cf33cf534827.md](../../cassettes/pen2/marcador-listar-estados-pen2--cf33cf534827.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `marcador-listar-estados-ufrj#1` → [marcador-listar-estados-ufrj--2957966bf6ab.md](../../cassettes/ufrj/marcador-listar-estados-ufrj--2957966bf6ab.md)
- `unidade-troca-e-volta-ufrj#1,2,3,4,6` → [unidade-troca-e-volta-ufrj--b2c6346c8f1e.md](../../cassettes/ufrj/unidade-troca-e-volta-ufrj--b2c6346c8f1e.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `marcador-listar-estados-pen3#1` → [marcador-listar-estados-pen3--bec8c23594cc.md](../../cassettes/pen3/marcador-listar-estados-pen3--bec8c23594cc.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `marcador-listar-estados-pen4#1` → [marcador-listar-estados-pen4--96cf765a9c69.md](../../cassettes/pen4/marcador-listar-estados-pen4--96cf765a9c69.md)

## go

Estado registrado no Todos: **demonstrada**.

- `marcador-listar-estados-go#1` → [marcador-listar-estados-go--dccec894637f.md](../../cassettes/go/marcador-listar-estados-go--dccec894637f.md)
- `unidade-troca-e-volta-go#1,2,3,4,6` → [unidade-troca-e-volta-go--adbfaefa1d78.md](../../cassettes/go/unidade-troca-e-volta-go--adbfaefa1d78.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
