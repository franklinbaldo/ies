---
type: CommandContract
title: Exclusão irreversível de processo com releitura pelo NUP
operation: processo.excluir
command: ies processo excluir NUP [--confirmar]
effect: write
implementation: complete
---

# Excluir processo

A prévia exige a oferta explícita e única `excluirProcesso()` na barra
do processo e confere a identidade da tela do nó.

Com `--confirmar`, a CLI lê o destino assinado publicado na tela do nó
tanto na função inline `excluirProcesso()` com `confirm(...)` literal (SEI
4.0) quanto na variável `var linkExcluirProcesso = '…';` (SEI 4.1/5.0),
confere o destino assinado e faz um único GET mutador. Em seguida,
invalida a identidade exata e os links de abertura no índice local e
envia uma pesquisa rápida pelo NUP a partir do Controle relido. A
confirmação exige a resposta esperada do envio e o aviso explícito de
zero resultados na mesma unidade. Se uma dessas respostas falhar, confira
antes de repetir o comando.

A [gravação do PEN1](../../cassettes/pen1/processo-excluir-pen1--fc4c8d59a2b2.md)
inclui o botão, o GET irreversível e duas respostas de pesquisa vazias.
Os corpos originais das pesquisas estão ausentes. O simulador oferece
a exclusão para o processo vazio que está aberto apenas na unidade de
origem e grava a identidade removida para responder à releitura. Validado
ao vivo em `pen1`, `pen2`, `pen3`, `pen4`, `ufrj` e `go` (`unb` em
`NOT_RUN` por timeout de rede) em
[12/12/2026](../../docs/validacao-live/2026-12-12-promocao-capacidades.md).
