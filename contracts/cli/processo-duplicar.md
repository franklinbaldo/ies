---
type: CommandContract
title: Duplicar processo com documentos selecionados
operation: processo.duplicar
command: ies processo duplicar NUP --documento NUMERO [--documento NUMERO ...] [--interessado NOME] [--com-relacionados] [--confirmar]
effect: write
implementation: complete
---

# Duplicar processo com documentos selecionados

```sh
ies --json processo duplicar NUP --documento NUMERO [--documento NUMERO ...] [--interessado NOME] [--com-relacionados]
ies --json processo duplicar NUP --documento NUMERO [--documento NUMERO ...] [--interessado NOME] [--com-relacionados] --confirmar
```

Forneça um ou mais números SEI que o formulário oferece (sem repetições). A
prévia mostra os documentos selecionados. Quando `--interessado NOME` é
informado, a CLI resolve o contato único via `contato_auto_completar_contexto_RI1225`
(`objAutoCompletarInteressado`) antes da prévia ou confirmação (recusando nome
ausente ou ambíguo antes de qualquer POST de duplicação) e preenche
`hdnIdInteressado` e `txtInteressado`. Quando `--com-relacionados` é informado,
a CLI valida `chkSinProcessosRelacionados` na tela e envia `chkSinProcessosRelacionados=on`
para copiar os relacionamentos do processo de origem.

A confirmação envia um POST com as caixas e `hdnInfraItensSelecionados` correspondentes
aos números pedidos, confere a seleção devolvida, abre o processo novo pela ação
publicada na resposta e relê a árvore (aceitando numeração própria sequencial atribuída
pela instalação aos documentos copiados).

O JSON da prévia e confirmação inclui `documentos` (`[{documento, id_documento, nome}]`),
preserva `documento`, `id_documento` e `nome` do primeiro item, e acrescenta
`interessado: {id, nome}` quando `--interessado` é pedido e `com_relacionados: true`
quando `--com-relacionados` é informado. Após confirmação inclui `novo_nup`,
`novo_id_procedimento`, `novos_documentos` (e `novo_documento` / `novo_id_documento`
do primeiro item). Se a resposta ou a releitura falhar, consulte a unidade antes de
tentar de novo.

A [gravação do PEN1](../../cassettes/pen1/processo-duplicar-pen1--edfdba8a1991.md)
mostra a seleção no aceite HTTP 200 e um novo processo com um documento.
Validado ao vivo em treinamento, inclusive `--interessado` e `--com-relacionados`
com releitura independente, em `pen1`, `pen2`, `pen3`, `pen4`, `ufrj` e `go`
(`unb` `NOT_RUN`) em 2026-12-13 ([relatório](../../docs/validacao-live/2026-12-13-avanco-busca-destinos-duplicar-prod.md));
uso em produção liberado.
