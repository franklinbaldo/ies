---
type: CommandContract
title: Concluir bloco de assinatura
description: Prévia e confirmação da conclusão individual de bloco de assinatura
operation: bloco.concluir
command: ies bloco concluir BLOCO [--confirmar]
effect: write
implementation: partial
---

# ies bloco concluir BLOCO [--confirmar]

Opera no SEI real (validado em treinamento nos estados `Gerado` e `Retornado`,
liberado em produção) e na bancada sintética. Identidade lexical. Lê a lista de
assinatura; exige estado `Gerado` ou `Retornado`, link de detalhe concordante e
oferta individual única na mesma linha (`acaoConcluir` / `bloco_concluir` no
SEI real ou oferta sintética), sem executar JavaScript.

Sem --confirmar, prévia sem POST. Com --confirmar, um POST mutador único, sem
retry nem seguir Location; relê a lista na mesma unidade. Se alvo oculto,
abre `Concluído` por POST de filtro inclusivo sobre o escopo completo de
estados publicados. Exige alvo lexical, estado `Concluído`, descrição e link de
detalhe concordantes.

JSON: `unidade`, `bloco`, `alterado` (`false` na prévia, `true` somente após
confirmação positiva; estado `Concluído` após releitura). Saída 1 sem recibo
em caso de erro, inclusive efeito incerto após POST.

Fonte: [card UnB](../../cassettes/unb/bloco-concluir-unb--2b056fc99dad.md),
[Replay da UnB](../../src/bloco/acervo/conclusao.rs) e
[validação ao vivo](../../docs/validacao-live/2026-12-12-avanco-blocos-documentos.md).
