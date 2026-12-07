---
type: Guide
title: Operações de escrita no processo
description: Evidências da duplicação seletiva de processos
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
