---
type: OperationEvidence
title: processo.prazo
operation: processo.prazo
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 20
unresolved_steps: 0
---

# processo.prazo

`ies processo prazo` consulta, define e exclui o prazo. A confirmação confere pelo
processo relido o prazo definido ou a sua ausência depois da exclusão.
[Ensaio de prazo nas sete instalações](../../docs/validacao-live/2026-11-10-processo-prazo-7-instalacoes.md) · [Teste de exclusão com releitura](../../tests/aies_prazo_cli/cenarios.rs#L159)

Os estados por instalação registram a matriz de demonstrações do Todos.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `processo-prazo-excluir-unb#3,5` → [processo-prazo-excluir-unb--ddc4180646df.md](../../cassettes/unb/processo-prazo-excluir-unb--ddc4180646df.md)
- `processo-prazo-unb#4,6,8` → [processo-prazo-unb--48614e412f28.md](../../cassettes/unb/processo-prazo-unb--48614e412f28.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `processo-prazo-pen1#4,6,8` → [processo-prazo-pen1--385023393116.md](../../cassettes/pen1/processo-prazo-pen1--385023393116.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `processo-prazo-pen2#4,6,8` → [processo-prazo-pen2--0031e7dc86be.md](../../cassettes/pen2/processo-prazo-pen2--0031e7dc86be.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `processo-prazo-excluir-ufrj#3,5` → [processo-prazo-excluir-ufrj--111a778ef4a4.md](../../cassettes/ufrj/processo-prazo-excluir-ufrj--111a778ef4a4.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `processo-prazo-excluir-pen3#3,5` → [processo-prazo-excluir-pen3--8c4b0af09040.md](../../cassettes/pen3/processo-prazo-excluir-pen3--8c4b0af09040.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `processo-prazo-pen4#4,6,8` → [processo-prazo-pen4--c39385cf9c29.md](../../cassettes/pen4/processo-prazo-pen4--c39385cf9c29.md)

## go

Estado registrado no Todos: **demonstrada**.

- `processo-prazo-go#4,8` → [processo-prazo-go--4d9b8462dae9.md](../../cassettes/go/processo-prazo-go--4d9b8462dae9.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
