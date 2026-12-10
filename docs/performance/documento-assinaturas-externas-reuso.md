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
| Índice aquecido com `--unidade TESTE` | 3 → 1 | A mesma oferta foi usada antes e depois. A sigla observada na sessão e o escopo do formulário dispensam trabalho e árvore. |

O replay da UFRJ confirmou duas releituras diretas em que o formulário
da lista publicou os IDs do documento e do processo e confirmou a
unidade numérica e o sistema da oferta.

[Bancada CLI](../../tests/aies_documento_assinaturas_externas_cli/ensaio.rs) · [Antes da mudança](https://github.com/franklinbaldo/ies/actions/runs/48505999362) · [Com a oferta guardada](https://github.com/franklinbaldo/ies/actions/runs/48505984104) · [Replay UFRJ](https://github.com/franklinbaldo/ies/actions/runs/48505609892)

## Processo aberto antes da lista

`ies processo NUP` já lê a árvore, confirma a unidade e registra a identidade
dos documentos. A barra de documento na gravação UFRJ publica o mesmo link
assinado usado pelo gerenciador. Ao guardar essa oferta sob sessão, unidade e
ID exato do documento, a listagem seguinte usa um GET: com a mesma preparação,
o subtotal da listagem cai de 2 para 1. A preparação `processo NUP` é igual nos
dois braços e fica fora desse subtotal.

[Bancada A/B](../../tests/aies_documento_assinaturas_externas_cli/ensaio.rs#L435) · [Replay da oferta](../../src/documento_assinaturas_externas/acervo.rs) · [Focal da jornada](https://github.com/franklinbaldo/ies/actions/runs/48548854348)

## Cancelamento seguido de consulta

A CLI lista as liberações, faz a prévia, confirma o cancelamento e lista
novamente. Sem índice, são 4 + 5 + 7 + 4 = 20 requisições. Com índice
inicialmente vazio nos dois braços, são 4 + 3 + 5 + 1 = 13 antes da
mudança e 4 + 2 + 4 + 1 = 11 com o reúso da lista. A economia está na
prévia e na confirmação. O POST continua único, seguido de releitura,
e a consulta final confere o estado no SEI.

[Bancada de cancelamento](../../tests/aies_comentarios_cli/assinaturas_externas/cancelamento_indexado.rs) · [Antes da mudança](https://github.com/franklinbaldo/ies/actions/runs/48507718721) · [Com a lista guardada](https://github.com/franklinbaldo/ies/actions/runs/48507690683) · [Replay UFRJ](https://github.com/franklinbaldo/ies/actions/runs/48507723590)

## Liberação de assinatura externa

A primeira prévia custa cinco requisições e guarda a oferta mesmo se
o gerenciador estiver vazio. Com a mesma oferta e o índice ativo, as
prévias seguintes passam de quatro para duas requisições. A confirmação
cai de seis para quatro. Ambas refazem a consulta do usuário. A
confirmação mantém um POST mutador e uma leitura posterior. Sem índice,
a prévia custa cinco e a confirmação custa sete.

[A/B anterior](https://github.com/franklinbaldo/ies/actions/runs/48509256194) · [A/B com reúso](https://github.com/franklinbaldo/ies/actions/runs/48509182650) · [Replay da UFRJ](https://github.com/franklinbaldo/ies/actions/runs/48508696871)
