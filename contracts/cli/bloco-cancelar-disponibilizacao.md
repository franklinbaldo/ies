---
type: CommandContract
title: Cancelar a disponibilização de bloco de assinatura
operation: bloco.cancelar_disponibilizacao
command: ies bloco cancelar-disponibilizacao BLOCO [--confirmar]
effect: write
implementation: full
---

# Cancelar a disponibilização de bloco de assinatura

Disponível para produção após validação nas 6 instalações de treinamento
alcançáveis (`PEN1`–`PEN4`, `UFRJ`, `GO`; `UnB` `NOT_RUN`) e na bancada sintética.
Execute `ies bloco cancelar-disponibilizacao BLOCO` na unidade geradora. A CLI preserva
o identificador literal e exige um bloco **Disponibilizado**, com
documentos e oferta de cancelamento na própria linha da lista.

Use `--confirmar` para enviar um único POST derivado de `frmBlocoLista`
(`bloco_cancelar_disponibilizacao` no SEI real ou rota sintética na bancada).
A CLI consulta novamente a lista, o cadastro de destinos (novamente publicado no estado **Gerado**)
e o detalhe do bloco para comprovar o estado **Gerado**, a oferta de redistribuição e a preservação
dos destinos e documentos na geradora. Se a resposta for incerta, consulte o
bloco antes de repetir. A bancada confere o estado das receptoras no SQLite.

Sem índice, a prévia faz quatro GETs e a confirmação faz oito GETs e um POST.
Com a oferta da lista guardada e confirmada na mesma sessão e unidade, a
prévia faz três GETs e a confirmação faz seis GETs e um POST.

A saída JSON inclui `bloco`, `unidade`, `antes`, `pretendido` e `cancelado`.
O campo `cancelado` só é verdadeiro depois da releitura positiva.
