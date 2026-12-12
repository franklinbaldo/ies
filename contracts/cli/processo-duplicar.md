---
type: CommandContract
title: Duplicar processo com um documento selecionado
operation: processo.duplicar
command: ies processo duplicar NUP --documento NUMERO [--confirmar]
effect: write
implementation: complete
---

# Duplicar processo com um documento selecionado

```sh
ies --json processo duplicar NUP --documento NUMERO
ies --json processo duplicar NUP --documento NUMERO --confirmar
```

Forneça o número SEI que o formulário oferece. A prévia mostra o documento
selecionado. A confirmação envia um POST com a caixa correspondente ao
número pedido. O IES confere a seleção devolvida, abre o processo novo
pela ação publicada na resposta e relê a árvore (aceitando numeração
própria sequencial atribuída pela instalação ao documento copiado). Esse
fluxo copia um documento e omite a opção de copiar processos relacionados.

O JSON da confirmação inclui `novo_nup`, `novo_id_procedimento`,
`novo_documento` e `novo_id_documento` após a conferência. Se a resposta ou a
releitura falhar, consulte a unidade antes de tentar de novo.

A [gravação do PEN1](../../cassettes/pen1/processo-duplicar-pen1--edfdba8a1991.md)
mostra a seleção no aceite HTTP 200 e um novo processo com um documento.
Validado ao vivo em treinamento (`pen1`, `pen2`, `pen3`, `pen4`, `ufrj`, `go`;
`unb` `NOT_RUN`) em 2026-12-12; uso em produção liberado.
