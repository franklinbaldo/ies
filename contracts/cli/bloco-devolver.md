---
type: CommandContract
title: Devolver bloco de assinatura
description: Prévia e confirmação sintéticas de devolução de bloco recebido
operation: bloco.devolver
command: ies bloco devolver BLOCO [--confirmar]
effect: write
implementation: partial
---

# ies bloco devolver BLOCO [--confirmar]

Exclusivamente na bancada `https://sei.test/sei`; outras origens são
recusadas antes de rede. A identidade é lexical. Lê Controle e lista de
assinatura; exige estado Recebido, link de detalhe concordante e oferta
única de devolução na mesma linha. Não executa JavaScript.

Sem --confirmar, apenas prévia, sem POST. Com --confirmar, exige
lista integral, detalhe integral e link de formulário sintético
associado ao vínculo ativo, deriva a submissão e faz um único POST.
Não segue Location nem repete a escrita. Relê Controle e lista na
mesma unidade; exige retirada exclusiva do bloco alvo, preservando
as outras linhas e a contagem. O recibo confirma a retirada na receptora,
não a releitura Web de outra unidade. A bancada multiunidade deve
ser conferida independentemente por teste SQLite da geradora e dos
demais receptores.

JSON candidato: unidade, bloco lido antes da operação, alterado
(false na prévia, true somente após confirmação). Saída 1 sem recibo
em caso de erro, incluindo efeito incerto após POST; consultar antes
de repetir.

Referências: [card UnB](../../cassettes/unb/bloco-devolver-unb--f91bc4cdddf0.md),
[card UFRJ](../../cassettes/ufrj/bloco-devolver-ufrj--5ec0a808f72d.md) e
HTML versionado do Todos `tests/paginas_reais/menu_blocos.html`.
Os cards registram bloco_retornar, não comprovam corpo do POST.
A oferta, formulário e transição multiunidade do anti-IES são hipótese
sintética, não replay original. Estado final Retornado quando o último
destinatário devolve ainda não foi comprovado no SEI original.
