---
type: OperationEvidence
title: usuario.listar_pesquisas_salvas
operation: usuario.listar_pesquisas_salvas
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: false
ies_implemented: true
upstream_steps: 7
unresolved_steps: 0
---

# usuario.listar_pesquisas_salvas

`ies usuario listar-pesquisas-salvas` lê a lista da sessão em três GETs.
O replay conferiu um registro na UnB e na UFRJ e zero explícito em
Goiás. Ensaio da CLI em treinamento `NOT_RUN`.
[Contrato](../cli/usuario-listar-pesquisas-salvas.md) ·
[Replay das três instalações](https://github.com/franklinbaldo/ies/actions/runs/47843072039).

Os estados abaixo pertencem ao Todos, não são vereditos do IES.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `usuario-listar-pesquisas-salvas-unb#1` → [usuario-listar-pesquisas-salvas-unb--0677a94c3998.md](../../cassettes/unb/usuario-listar-pesquisas-salvas-unb--0677a94c3998.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `usuario-listar-pesquisas-salvas-pen1#1` → [usuario-listar-pesquisas-salvas-pen1--98955b2290bf.md](../../cassettes/pen1/usuario-listar-pesquisas-salvas-pen1--98955b2290bf.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `usuario-listar-pesquisas-salvas-pen2#1` → [usuario-listar-pesquisas-salvas-pen2--73fb5e46dbb5.md](../../cassettes/pen2/usuario-listar-pesquisas-salvas-pen2--73fb5e46dbb5.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `usuario-listar-pesquisas-salvas-ufrj#1` → [usuario-listar-pesquisas-salvas-ufrj--4db317beb1c8.md](../../cassettes/ufrj/usuario-listar-pesquisas-salvas-ufrj--4db317beb1c8.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `usuario-listar-pesquisas-salvas-pen3#1` → [usuario-listar-pesquisas-salvas-pen3--8220eb1ac559.md](../../cassettes/pen3/usuario-listar-pesquisas-salvas-pen3--8220eb1ac559.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `usuario-listar-pesquisas-salvas-pen4#1` → [usuario-listar-pesquisas-salvas-pen4--b56a7f862c4f.md](../../cassettes/pen4/usuario-listar-pesquisas-salvas-pen4--b56a7f862c4f.md)

## go

Estado registrado no Todos: **demonstrada**.

- `usuario-listar-pesquisas-salvas-go#1` → [usuario-listar-pesquisas-salvas-go--fbd1e22b7b97.md](../../cassettes/go/usuario-listar-pesquisas-salvas-go--fbd1e22b7b97.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
