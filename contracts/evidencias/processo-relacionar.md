---
type: OperationEvidence
title: processo.relacionar
operation: processo.relacionar
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 8
unresolved_steps: 0
---

# processo.relacionar

O IES oferece prévia, adição e remoção com confirmação por POST único e
releitura independente. Os estados por instalação na primeira parte
vêm da matriz de demonstrações do Todos. Os ensaios do IES estão na
seção [Evidência própria IES #258](#evidência-própria-ies-258).

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## unb

Estado registrado no Todos: **demonstrada**.

- `processo-escritas-unb#6` → [processo-escritas-unb--47c0acc994ac.md](../../cassettes/unb/processo-escritas-unb--47c0acc994ac.md)

## pen1

Estado registrado no Todos: **demonstrada**.

- `processo-escritas-pen1#6` → [processo-escritas-pen1--1332f6c7cd6d.md](../../cassettes/pen1/processo-escritas-pen1--1332f6c7cd6d.md)
- `processo-relacionar-remover-pen1#4` → [processo-relacionar-remover-pen1--3ed1bd40300e.md](../../cassettes/pen1/processo-relacionar-remover-pen1--3ed1bd40300e.md)

## pen2

Estado registrado no Todos: **demonstrada**.

- `processo-escritas-pen2#6` → [processo-escritas-pen2--fa172ed36530.md](../../cassettes/pen2/processo-escritas-pen2--fa172ed36530.md)

## ufrj

Estado registrado no Todos: **demonstrada**.

- `processo-escritas-ufrj#6` → [processo-escritas-ufrj--d21a20db9b10.md](../../cassettes/ufrj/processo-escritas-ufrj--d21a20db9b10.md)

## pen3

Estado registrado no Todos: **demonstrada**.

- `processo-escritas-pen3#6` → [processo-escritas-pen3--cc4742d79c53.md](../../cassettes/pen3/processo-escritas-pen3--cc4742d79c53.md)

## pen4

Estado registrado no Todos: **demonstrada**.

- `processo-escritas-pen4#6` → [processo-escritas-pen4--bc8c8929ced1.md](../../cassettes/pen4/processo-escritas-pen4--bc8c8929ced1.md)

## go

Estado registrado no Todos: **demonstrada**.

- `processo-escritas-go#6` → [processo-escritas-go--841b0341a184.md](../../cassettes/go/processo-escritas-go--841b0341a184.md)

## Limite da evidência

As respostas HTTP de ambientes públicos não comprovam, sozinhas,
corpos integrais de POST, paridade da CLI ou efeito de uma escrita.
Exija conferência pós-operação antes de declarar sucesso.

Consulte [cassettes](../../docs/cassettes.md),
[SEI empiricamente](../../docs/como-o-sei-funciona/README.md)
e [contrato provisório](../cli.md).

## Evidência própria IES #258

- [Contrato da operação](../cli/processo-relacionar.md).
- [Decisão](../../docs/decisoes/processo-relacionar.md).
- [Testes estruturais](../../src/processo_relacionar/tests.rs) e
  [testes da CLI](../../tests/cli_processo_relacionar.rs).
- [Ensaio da UnB em treinamento, 10/11/2026](../../docs/validacao-live/2026-11-10-processo-relacionar-andamento-unb.md): a adição e a remoção terminaram com saída 0 e releitura; duas tentativas anteriores de remoção foram recusadas antes do POST. O próprio relatório ressalva que o passo live corrigido usou um build de diagnóstico com `inner_html()`; a implementação final com `raw()` foi conferida offline contra o HTML registrado.
- [Cobertura das sete instalações, 10/11/2026](../../docs/validacao-live/2026-11-10-cobertura-7-instalacoes.md): além da UnB ensaiada antes, adição e remoção passaram com saída 0 e releitura independente em PEN1, PEN2, PEN3, PEN4, UFRJ e GO; o relatório registra ausência de resíduo de relacionamento. A decisão registrada aprova a escrita para produção.
- A cobertura se limita às jornadas, instalações de treinamento e perfis
  usados nos relatórios. A paridade com o Todos depende de confronto
  semântico das cassettes.
