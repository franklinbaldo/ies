---
type: OperationEvidence
title: processo.criar
operation: processo.criar
source: todos-demonstration-matrix
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
writes: true
ies_implemented: true
upstream_steps: 235
unresolved_steps: 0
---

# processo.criar

Os estados por instalação registram a matriz de demonstrações do Todos.
A CLI do IES cria o processo com um POST e confere a nova identidade
em releituras independentes. A criação passou nas sete instalações de
treinamento em 10 de novembro de 2026. A bancada também comparou os
campos do POST de criação pública com os bytes capturados em Goiás.
[Contrato](../cli/processo-criar.md) ·
[Ensaio da CLI](../../docs/validacao-live/2026-11-10-escritas-em-lote-7-instalacoes.md) ·
[Comparação do POST de Goiás](../../docs/validacao-live/2026-12-06-go-criacao-post.md)

As referências #N são passos de roteiro; o link leva à revisão com
o mesmo cenário, mas ainda não certifica igualdade de revisão.
Confronte os hashes com o manifesto atual antes de alegar paridade.

## Evidência por instalação

- [unb](detalhes/processo-criar/unb.md) — demonstrada
- [pen1](detalhes/processo-criar/pen1.md) — demonstrada
- [pen2](detalhes/processo-criar/pen2.md) — demonstrada
- [ufrj](detalhes/processo-criar/ufrj.md) — demonstrada
- [pen3](detalhes/processo-criar/pen3.md) — demonstrada
- [pen4](detalhes/processo-criar/pen4.md) — demonstrada
- [go](detalhes/processo-criar/go.md) — demonstrada

## Limite probatório

Consulte os links por instalação, a cassette original e a releitura pós-efeito.


## Avanço sintético da PR #283

O IES agora reconhece a hipótese legal publicada pelo AJAX do cadastro
restrito, sem executar scripts; recusa seleções não únicas antes da
escrita. Cenários: `src/processo_criar/tests_hipotese.rs` e
`src/processo_criar/cadastro.rs`. Prévia sintética 4.0 com AJAX:
**4 pedidos**; confirmação sintética: **7 pedidos**, um único
POST criador e duas leituras posteriores. Os exemplos vêm da
captura `todos@323eb01`, não de replay da cassette original.

`ies_implemented: false` permanece até demonstração de todos os
critérios da issue #245, incluindo replay e validação ao vivo.

## Replay original e escolha explícita (#245)

O replay offline original validou **15 cassettes, 83 respostas** por
SHA, schema e instalação, sem pedido ao SEI. Foram 59 lidas,
3 recusadas e 21 não aplicáveis. As duas respostas AJAX não únicas
da UnB permanecem recusadas sem escolha do usuário. O novo argumento
`--hipotese-legal ID#NOME` permite selecionar uma opção cuja
identidade e nome tenham sido observados na resposta XML da mesma
sessão; não seleciona automaticamente nem altera as contagens.
Exercícios com transporte sintético não substituem confirmação live.
Sem prova autenticada de prévia → um único POST → duas leituras em
instalação de treinamento, `ies_implemented: false` permanece.
