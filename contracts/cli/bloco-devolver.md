---
type: CommandContract
title: Devolver bloco de assinatura
description: Prévia e confirmação da devolução de bloco recebido
operation: bloco.devolver
command: ies bloco devolver BLOCO [--confirmar]
effect: write
implementation: partial
---

# ies bloco devolver BLOCO [--confirmar]

Opera no SEI real (validado em treinamento entre unidades distintas e liberado
em produção) e na bancada sintética. A identidade é lexical.
A CLI consulta a lista de assinatura e exige estado **Recebido**, link de
detalhe concordante e oferta única de devolução na mesma linha
(`acaoRetornarBloco` / `bloco_retornar` no SEI real ou oferta sintética).

Sem --confirmar, apenas prévia, sem POST. Com --confirmar, exige lista e
detalhe integrais, deriva a submissão diretamente em `frmBlocoLista` (ou via
formulário sintético) e faz um único POST. Após o POST, confere o `Location`
e relê a lista na mesma unidade (consultando o filtro inclusivo quando
necessário) para confirmar a retirada do bloco alvo e a preservação das outras
linhas. Na geradora, o bloco passa a `Retornado`.

JSON: `unidade`, `bloco` lido antes da operação, `alterado` (`false` na prévia,
`true` somente após confirmação). Saída 1 sem recibo em caso de erro, incluindo
efeito incerto após POST.

Referências: [card UnB](../../cassettes/unb/bloco-devolver-unb--f91bc4cdddf0.md),
[card UFRJ](../../cassettes/ufrj/bloco-devolver-ufrj--5ec0a808f72d.md),
[Teste de replay da UFRJ](../../src/bloco/acervo/devolucao.rs) e
[validação ao vivo](../../docs/validacao-live/2026-12-12-avanco-blocos-documentos.md).
