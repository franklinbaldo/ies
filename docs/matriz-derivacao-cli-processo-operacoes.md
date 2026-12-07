---
type: Guide
title: Operações de escrita no processo
description: Evidências da duplicação seletiva e do envio de processo por e-mail
---

# Operações de escrita no processo

Parte da [matriz de capacidades](matriz-derivacao-cli.md).

## Duplicar com um documento

`ies processo duplicar NUP --documento NUMERO` prepara a seleção sem
escrever. Com `--confirmar`, a CLI envia um POST e relê o novo processo
pela árvore e pelo cadastro. A seleção usa o número exato do documento.
A bancada confirmou a cópia de um entre dois documentos homônimos e
a preservação da versão atual.

O replay do PEN1 verificou a oferta, o aceite e as releituras. A gravação
não inclui o corpo original do POST. Ensaio da CLI no SEI de treinamento
`NOT_RUN`.
[Contrato](../contracts/cli/processo-duplicar.md) ·
[PR #1127](https://github.com/franklinbaldo/ies/pull/1127) ·
[Replay PEN1](https://github.com/franklinbaldo/ies/actions/runs/47873709163) ·
[CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47873723584)

## Enviar processo por e-mail

`ies processo enviar-email NUP` abre a oferta do nó raiz. A confirmação
envia o formulário sem anexos e exige um novo andamento de correspondência
no histórico daquele processo. A bancada usa um destinatário sintético e
registra o andamento em SQLite.

O replay conferiu oferta, aceite e releitura no PEN1 e em Goiás. O acervo
omitiu o corpo original dos POSTs. A entrega ao destinatário e o ensaio da
CLI em treinamento seguem sem verificação.
[Contrato](../contracts/cli/processo-enviar-email.md) ·
[PR #1186](https://github.com/franklinbaldo/ies/pull/1186) ·
[Replay](https://github.com/franklinbaldo/ies/actions/runs/47893126085) ·
[CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47893133094)
