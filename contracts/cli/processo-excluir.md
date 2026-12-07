---
type: CommandContract
title: Exclusão irreversível de processo com releitura pelo NUP
operation: processo.excluir
command: ies processo excluir NUP [--confirmar]
effect: write
implementation: partial
---

# Excluir processo

A prévia exige a oferta explícita e única `excluirProcesso()` na barra
do processo e confere a identidade da tela do nó.

`--confirmar` é restrito a origens de treinamento e à bancada. A CLI
lê a função publicada, confere o destino assinado e faz um único GET
mutador. Em seguida, invalida a identidade no índice local e envia uma
pesquisa rápida pelo NUP a partir do Controle relido. A confirmação
exige o aviso explícito de zero resultados na mesma unidade. Uma falha
na releitura deixa o efeito incerto, sem repetir a exclusão.

A [gravação do PEN1](../../cassettes/pen1/processo-excluir-pen1--fc4c8d59a2b2.md)
inclui o botão, o GET irreversível e duas respostas de pesquisa vazias.
Os corpos originais das pesquisas estão ausentes. O simulador oferece
a exclusão para o processo vazio que está aberto apenas na unidade de
origem e grava a identidade removida para responder à releitura.
Ensaio da CLI em treinamento `NOT_RUN`.
