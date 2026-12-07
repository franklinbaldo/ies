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

## Excluir processo

`ies processo excluir NUP` oferece prévia. A confirmação confere a
função publicada, envia um único GET e pesquisa o mesmo NUP a partir de
um Controle recém-lido. O replay PEN1 associa o GET à oferta e verifica
duas respostas independentes sem resultado. Os corpos originais dessas
pesquisas seguem sem verificação.

A bancada preservou o processo vizinho, recusou a exclusão de um
processo com documento e conferiu a ausência depois da escrita.
Ensaio da CLI em treinamento `NOT_RUN`.
[Contrato](../contracts/cli/processo-excluir.md) ·
[PR #1195](https://github.com/franklinbaldo/ies/pull/1195) ·
[Replay](https://github.com/franklinbaldo/ies/actions/runs/47897084702) ·
[CI e bancada](https://github.com/franklinbaldo/ies/actions/runs/47897078578/job/146902469293)

## Juntar PDFs ao processo

`ies processo juntar NUP --arquivo PDF --tipo TIPO` consulta a oferta
de cadastro. Com `--confirmar`, a CLI junta PDFs nato-digitais de acesso
público e relê cada documento. Se o resultado ficar incerto, interrompe
o lote e informa os itens já confirmados.

O replay da UnB conferiu o recibo e o documento na árvore relida. A
bancada conferiu os bytes dos dois PDFs pelo número SEI e a interrupção
do lote após a segunda juntada ficar incerta. Acesso restrito,
digitalização, outros formatos e ensaio da CLI em treinamento seguem
pendentes.
[Contrato](../contracts/cli/processo-juntar.md) ·
[PR #1201](https://github.com/franklinbaldo/ies/pull/1201) ·
[Replay UnB](https://github.com/franklinbaldo/ies/actions/runs/47902698824) ·
[CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47904829523/job/146926606160)

## Liberar acesso externo integral ao processo

`ies processo liberar-acesso-externo NUP` resolve o destinatário e
mostra na prévia o contato, o e-mail, o motivo e o prazo. A confirmação
envia uma liberação e relê a lista para conferir o destinatário exato.
A bancada verificou o efeito e recusou homônimos e e-mail divergente
sem gravar outra liberação.

O replay do PEN1 conferiu o formulário, as consultas do destinatário,
o redirecionamento e a releitura. O corpo original do POST e o ensaio da
CLI em treinamento seguem sem verificação.
[Contrato](../contracts/cli/processo-liberar-acesso-externo.md) ·
[PR #1205](https://github.com/franklinbaldo/ies/pull/1205) ·
[Replay PEN1](https://github.com/franklinbaldo/ies/actions/runs/47908112329) ·
[Suíte da CLI contra o anti-IES](https://github.com/franklinbaldo/ies/actions/runs/47907072500/job/146934331507)
