---
type: Guide
title: Custo de listar assinaturas externas
description: Medição CLI a frio e com ofertas guardadas no índice local
---

# Custo de listar assinaturas externas

Cada chamada roda em um processo CLI novo. As chamadas indexadas
compartilham a sessão sintética e o SQLite. A bancada compara o número
SEI, o processo e as liberações retornadas e confere a contagem JSON
com a trilha do proxy local.

| Cenário | Requisições | Caminho |
| --- | ---: | --- |
| Índice desligado ou inicialmente vazio | 5 | Controle, pesquisa, trabalho, árvore e lista |
| Árvore guardada, sem a oferta direta | 2 | Árvore e lista |
| Oferta direta guardada | 1 | Lista |
| Índice aquecido com `--unidade TESTE` | 3 | Trabalho para conferir a sigla, árvore e lista |

O replay da UFRJ confirmou duas releituras diretas em que o formulário
da lista publicou os IDs do documento e do processo e confirmou a
unidade numérica da oferta.

[Bancada CLI](../../tests/aies_documento_assinaturas_externas_cli/ensaio.rs) · [Replay UFRJ](https://github.com/franklinbaldo/ies/actions/runs/48472782642)
