---
type: CommandContract
title: Cancelar a disponibilização de bloco de assinatura ou reunião
operation: bloco.cancelar_disponibilizacao
command: ies bloco cancelar-disponibilizacao BLOCO [--tipo assinatura|reuniao] [--confirmar]
effect: write
implementation: implemented
---

# Cancelar a disponibilização de bloco de assinatura ou reunião

Execute `ies bloco cancelar-disponibilizacao BLOCO [--tipo assinatura|reuniao]` na unidade geradora (no SEI real via ação inline `acaoCancelarDisponibilizacao` para `bloco_cancelar_disponibilizacao`, ou na bancada sintética `https://sei.test/sei`). Blocos internos (`--tipo interno`) são recusados antes de mutar estado. A CLI preserva o identificador literal e exige um bloco **Disponibilizado**, com itens e oferta de cancelamento na própria linha da lista (e destinos na bancada sintética quando aplicável).

Use `--confirmar` para enviar um único POST derivado do formulário publicado.
A CLI consulta novamente a lista, o cadastro de destinos e o detalhe do bloco
para comprovar o estado **Gerado**, a oferta de redistribuição e a preservação
dos destinos e documentos na geradora. Se a resposta for incerta, consulte o
bloco antes de repetir. A bancada confere o estado das receptoras no SQLite.

Sem índice, a prévia faz quatro GETs e a confirmação faz oito GETs e um POST.
Com a oferta da lista guardada e confirmada na mesma sessão e unidade, a
prévia faz três GETs e a confirmação faz seis GETs e um POST.

A saída JSON inclui `bloco`, `unidade`, `antes`, `pretendido` e `cancelado`.
O campo `cancelado` só é verdadeiro depois da releitura positiva.
