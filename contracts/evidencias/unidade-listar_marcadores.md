---
type: OperationEvidence
title: unidade.listar_marcadores
operation: unidade.listar_marcadores
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: false
ies_implemented: true
upstream_steps: 41
unresolved_steps: 0
---

# unidade.listar_marcadores

`ies marcador listar` consulta o catálogo da unidade. A bancada e o replay cobrem a
leitura por situação e a troca temporária do filtro S/N com restauração.
[Teste do catálogo de marcadores](../../tests/aies_marcadores_cli/catalogo_unidade.rs#L369) · [Replay do filtro e restauração](https://github.com/franklinbaldo/ies/actions/runs/47829923878)

Os estados por instalação registram a matriz de demonstrações do Todos.

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `indice-consultar-unb#1` → [indice-consultar-unb--73c21d25dc08.md](../../cassettes/unb/indice-consultar-unb--73c21d25dc08.md)
- `marcador-ciclo-completo-unb#9,16` → [marcador-ciclo-completo-unb--b24fe5a425ac.md](../../cassettes/unb/marcador-ciclo-completo-unb--b24fe5a425ac.md)
- `marcador-escritas-unb#24` → [marcador-escritas-unb--d380f9b1bd77.md](../../cassettes/unb/marcador-escritas-unb--d380f9b1bd77.md)
- `marcador-listar-estados-unb#2,3,4` → [marcador-listar-estados-unb--c47ad7e28f89.md](../../cassettes/unb/marcador-listar-estados-unb--c47ad7e28f89.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `indice-consultar-pen1#1` → [indice-consultar-pen1--dea7fadca62b.md](../../cassettes/pen1/indice-consultar-pen1--dea7fadca62b.md)
- `marcador-escritas-pen1#24` → [marcador-escritas-pen1--7b1fc804189f.md](../../cassettes/pen1/marcador-escritas-pen1--7b1fc804189f.md)
- `marcador-listar-estados-pen1#2,3,4` → [marcador-listar-estados-pen1--8358611b6263.md](../../cassettes/pen1/marcador-listar-estados-pen1--8358611b6263.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `indice-consultar-pen2#1` → [indice-consultar-pen2--7fb24f83db46.md](../../cassettes/pen2/indice-consultar-pen2--7fb24f83db46.md)
- `marcador-escritas-pen2#24` → [marcador-escritas-pen2--50f1ece0ccfa.md](../../cassettes/pen2/marcador-escritas-pen2--50f1ece0ccfa.md)
- `marcador-listar-estados-pen2#2,3,4` → [marcador-listar-estados-pen2--cf33cf534827.md](../../cassettes/pen2/marcador-listar-estados-pen2--cf33cf534827.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `indice-consultar-ufrj#1` → [indice-consultar-ufrj--83d2bfaa1486.md](../../cassettes/ufrj/indice-consultar-ufrj--83d2bfaa1486.md)
- `marcador-ciclo-completo-ufrj#9,16` → [marcador-ciclo-completo-ufrj--df3d0397e396.md](../../cassettes/ufrj/marcador-ciclo-completo-ufrj--df3d0397e396.md)
- `marcador-escritas-ufrj#24` → [marcador-escritas-ufrj--93c12886b4dd.md](../../cassettes/ufrj/marcador-escritas-ufrj--93c12886b4dd.md)
- `marcador-listar-estados-ufrj#2,3,4` → [marcador-listar-estados-ufrj--2957966bf6ab.md](../../cassettes/ufrj/marcador-listar-estados-ufrj--2957966bf6ab.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `indice-consultar-pen3#1` → [indice-consultar-pen3--980ae693ee6f.md](../../cassettes/pen3/indice-consultar-pen3--980ae693ee6f.md)
- `marcador-escritas-pen3#24` → [marcador-escritas-pen3--23493f6979fa.md](../../cassettes/pen3/marcador-escritas-pen3--23493f6979fa.md)
- `marcador-listar-estados-pen3#2,3,4` → [marcador-listar-estados-pen3--bec8c23594cc.md](../../cassettes/pen3/marcador-listar-estados-pen3--bec8c23594cc.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `indice-consultar-pen4#1` → [indice-consultar-pen4--a1c6e3390c0d.md](../../cassettes/pen4/indice-consultar-pen4--a1c6e3390c0d.md)
- `marcador-escritas-pen4#24` → [marcador-escritas-pen4--584db9430706.md](../../cassettes/pen4/marcador-escritas-pen4--584db9430706.md)
- `marcador-listar-estados-pen4#2,3,4` → [marcador-listar-estados-pen4--96cf765a9c69.md](../../cassettes/pen4/marcador-listar-estados-pen4--96cf765a9c69.md)

## go

Estado registrado no Todos: **demonstrada**.

- `indice-consultar-go#1` → [indice-consultar-go--769fdb6876ca.md](../../cassettes/go/indice-consultar-go--769fdb6876ca.md)
- `marcador-ciclo-completo-go#9,16` → [marcador-ciclo-completo-go--ee16e8e455ef.md](../../cassettes/go/marcador-ciclo-completo-go--ee16e8e455ef.md)
- `marcador-escritas-go#24` → [marcador-escritas-go--7c45b39d550f.md](../../cassettes/go/marcador-escritas-go--7c45b39d550f.md)
- `marcador-listar-estados-go#2,3,4` → [marcador-listar-estados-go--dccec894637f.md](../../cassettes/go/marcador-listar-estados-go--dccec894637f.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).
