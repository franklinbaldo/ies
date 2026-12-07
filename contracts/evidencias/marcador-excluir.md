---
type: OperationEvidence
title: marcador.excluir
operation: marcador.excluir
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 10
unresolved_steps: 0
---

# marcador.excluir

`ies marcador excluir` confere a unidade e o ID antes da confirmação.
Na bancada, o comando envia um POST e exige que apenas o marcador
solicitado desapareça da lista relida. Ensaio em treinamento `NOT_RUN`.
[Contrato](../cli/marcador-excluir.md) ·
[Suíte Rust da exclusão](https://github.com/franklinbaldo/ies/actions/runs/47678990162).

Os estados abaixo pertencem ao Todos, não são vereditos do IES.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `marcador-ciclo-completo-unb#15` → [marcador-ciclo-completo-unb--b24fe5a425ac.md](../../cassettes/unb/marcador-ciclo-completo-unb--b24fe5a425ac.md)
- `marcador-escritas-unb#23` → [marcador-escritas-unb--d380f9b1bd77.md](../../cassettes/unb/marcador-escritas-unb--d380f9b1bd77.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `marcador-escritas-pen1#23` → [marcador-escritas-pen1--7b1fc804189f.md](../../cassettes/pen1/marcador-escritas-pen1--7b1fc804189f.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `marcador-escritas-pen2#23` → [marcador-escritas-pen2--50f1ece0ccfa.md](../../cassettes/pen2/marcador-escritas-pen2--50f1ece0ccfa.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `marcador-ciclo-completo-ufrj#15` → [marcador-ciclo-completo-ufrj--df3d0397e396.md](../../cassettes/ufrj/marcador-ciclo-completo-ufrj--df3d0397e396.md)
- `marcador-escritas-ufrj#23` → [marcador-escritas-ufrj--93c12886b4dd.md](../../cassettes/ufrj/marcador-escritas-ufrj--93c12886b4dd.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `marcador-escritas-pen3#23` → [marcador-escritas-pen3--23493f6979fa.md](../../cassettes/pen3/marcador-escritas-pen3--23493f6979fa.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `marcador-escritas-pen4#23` → [marcador-escritas-pen4--584db9430706.md](../../cassettes/pen4/marcador-escritas-pen4--584db9430706.md)

## go

Estado registrado no Todos: **demonstrada**.

- `marcador-ciclo-completo-go#15` → [marcador-ciclo-completo-go--ee16e8e455ef.md](../../cassettes/go/marcador-ciclo-completo-go--ee16e8e455ef.md)
- `marcador-escritas-go#23` → [marcador-escritas-go--7c45b39d550f.md](../../cassettes/go/marcador-escritas-go--7c45b39d550f.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
