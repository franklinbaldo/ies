---
type: OperationEvidence
title: bloco.devolver
operation: bloco.devolver
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 3
unresolved_steps: 0
---

# bloco.devolver

Os estados por instalação registram a matriz de demonstrações do Todos.
A CLI confirma a devolução de um bloco recebido na bancada e preserva o
outro destinatário.
[Referência da operação](../cli/bloco-devolver.md) · [Evidência do IES](../../tests/aies_bloco_cli/devolver.rs)

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `bloco-devolver-unb#8` → [bloco-devolver-unb--f91bc4cdddf0.md](../../cassettes/unb/bloco-devolver-unb--f91bc4cdddf0.md)

## pen1

Estado registrado no Todos: **na**.

Motivo registrado: a conta só opera a unidade TESTE: medido em 2026-10-20, usuario.listar_unidades devolve só TESTE no PEN1, e devolver o bloco exige entrar como a unidade de destino, onde ele chega Recebido (TESTE_1_1 ou TESTE_1_2, que a conta não troca); o ciclo da origem (disponibilizar e cancelar a disponibilização) está demonstrado no bloco-disponibilizar

Nenhum passo de prova publicado nesta célula.


## pen2

Estado registrado no Todos: **na**.

Motivo registrado: a conta só opera a unidade TESTE: medido em 2026-10-20, usuario.listar_unidades devolve só TESTE no PEN2, e devolver o bloco exige entrar como a unidade de destino, onde ele chega Recebido (TESTE_1_1 ou TESTE_1_2, que a conta não troca); o ciclo da origem (disponibilizar e cancelar a disponibilização) está demonstrado no bloco-disponibilizar

Nenhum passo de prova publicado nesta célula.


## ufrj

Estado registrado no Todos: **demonstrada**.

- `bloco-devolver-ufrj#8` → [bloco-devolver-ufrj--5ec0a808f72d.md](../../cassettes/ufrj/bloco-devolver-ufrj--5ec0a808f72d.md)

## pen3

Estado registrado no Todos: **na**.

Motivo registrado: a conta só opera a unidade TESTE: medido em 2026-10-20, usuario.listar_unidades devolve só TESTE no PEN3, e devolver o bloco exige entrar como a unidade de destino, onde ele chega Recebido (TESTE_1_1 ou TESTE_1_2, que a conta não troca); o ciclo da origem (disponibilizar e cancelar a disponibilização) está demonstrado no bloco-disponibilizar

Nenhum passo de prova publicado nesta célula.


## pen4

Estado registrado no Todos: **na**.

Motivo registrado: a conta só opera a unidade TESTE: medido em 2026-10-20, usuario.listar_unidades devolve só TESTE no PEN4, e devolver o bloco exige entrar como a unidade de destino, onde ele chega Recebido (TESTE_1_1 ou TESTE_1_2, que a conta não troca); o ciclo da origem (disponibilizar e cancelar a disponibilização) está demonstrado no bloco-disponibilizar

Nenhum passo de prova publicado nesta célula.


## go

Estado registrado no Todos: **demonstrada**.

- `bloco-devolver-go#8` → [bloco-devolver-go--87741a72a8c9.md](../../cassettes/go/bloco-devolver-go--87741a72a8c9.md), [bloco-devolver-go--d0951370f2d8.md](../../cassettes/go/bloco-devolver-go--d0951370f2d8.md) (revisões não desambiguadas)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
