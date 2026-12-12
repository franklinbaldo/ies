---
type: CommandContract
title: Cancelar a disponibilização de bloco de assinatura
operation: bloco.cancelar_disponibilizacao
command: ies bloco cancelar-disponibilizacao BLOCO [--confirmar]
effect: write
implementation: partial
---

# Cancelar a disponibilização de bloco de assinatura

Execute `ies bloco cancelar-disponibilizacao BLOCO [--confirmar]` na unidade
geradora (SEI real e bancada sintética). A CLI preserva o identificador literal
e exige um bloco **Disponibilizado**, com documentos e oferta de cancelamento na
própria linha da lista (`acaoCancelarDisponibilizacao` /
`bloco_cancelar_disponibilizacao` no SEI real ou formulário sintético).

Use `--confirmar` para enviar um único POST derivado da lista ou do formulário
publicado. A CLI consulta novamente a lista, o cadastro de destinos e o detalhe
do bloco para comprovar o estado **Gerado**, a oferta de redistribuição e a
preservação dos destinos e documentos na geradora. Se a resposta for incerta,
consulte o bloco antes de repetir.

A saída JSON inclui `bloco`, `unidade`, `antes`, `pretendido` e `cancelado`.
O campo `cancelado` só é verdadeiro depois da releitura positiva.
Validado ao vivo nas instalações de treinamento
(`docs/validacao-live/2026-12-12-avanco-blocos-documentos.md`).
