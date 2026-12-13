---
type: CommandContract
title: Duplicar processo com documentos selecionados
operation: processo.duplicar
command: ies processo duplicar NUP --documento NUMERO [--documento NUMERO ...] [--confirmar]
effect: write
implementation: complete
---

# Duplicar processo com documentos selecionados

```sh
ies --json processo duplicar NUP --documento NUMERO [--documento NUMERO ...]
ies --json processo duplicar NUP --documento NUMERO [--documento NUMERO ...] --confirmar
```

Forneça um ou mais números SEI que o formulário oferece (sem repetições). A
prévia mostra os documentos selecionados. A confirmação envia um POST com as
caixas e `hdnInfraItensSelecionados` correspondentes aos números pedidos. O IES
confere a seleção devolvida, abre o processo novo pela ação publicada na
resposta e relê a árvore (aceitando numeração própria sequencial atribuída pela
instalação aos documentos copiados). Esse fluxo copia os documentos pedidos e
omite a opção de copiar processos relacionados.

O JSON da prévia e confirmação inclui `documentos` (`[{documento, id_documento, nome}]`) e preserva `documento`, `id_documento` e `nome` do primeiro item; após confirmação inclui `novo_nup`, `novo_id_procedimento`, `novos_documentos` (e `novo_documento` / `novo_id_documento` do primeiro item). Se a resposta ou a releitura falhar, consulte a unidade antes de tentar de novo.

A [gravação do PEN1](../../cassettes/pen1/processo-duplicar-pen1--edfdba8a1991.md)
mostra a seleção no aceite HTTP 200 e um novo processo com um documento.
Validado ao vivo em treinamento (`pen1`, `pen2`, `pen3`, `pen4`, `ufrj`, `go`;
`unb` `NOT_RUN`) em 2026-12-12; uso em produção liberado.
