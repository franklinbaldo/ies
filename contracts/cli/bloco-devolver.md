---
type: CommandContract
title: Preparar devolução de bloco de assinatura
description: Prévia sintética de devolução de bloco recebido sem escrita
operation: bloco.devolver
command: ies bloco devolver BLOCO
effect: read
implementation: partial
---

# ies bloco devolver BLOCO

Fatia inicial exclusivamente na bancada `https://sei.test/sei`; outras
origens são recusadas antes de rede. Sem opção de confirmação neste
candidato. Lê Controle e a lista de assinatura; exige identidade lexical
exata, estado Recebido, link de detalhe concordante e oferta única de
devolução publicada na mesma linha. Não executa JavaScript, não abre o
detalhe nem envia POST. JSON: unidade, bloco lido, alterado (false).
A saída humana explicita que nada foi alterado.

Referências: [card UnB](../../cassettes/unb/bloco-devolver-unb--f91bc4cdddf0.md),
[card UFRJ](../../cassettes/ufrj/bloco-devolver-ufrj--5ec0a808f72d.md) e
HTML versionado do Todos `tests/paginas_reais/menu_blocos.html`.
Os cards registram bloco_retornar, não comprovam corpo do POST.
A oferta do anti-IES é uma hipótese sintética, não replay original.

Confirmação, transição multiunidade e replay original continuam pendentes.
