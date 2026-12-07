---
type: Guide
title: Operações de escrita em documentos
description: Evidências de publicação e exclusão documental na matriz de capacidades do IES
---

# Operações de escrita em documentos

Parte da [matriz de documento](matriz-derivacao-cli-documento.md).

## Cancelar agendamento de publicação

`ies documento cancelar-publicacao DOC --publicacao ID` oferece a
prévia do agendamento. A confirmação deriva um POST da oferta e
relê a árvore para verificar que o mesmo documento volta a oferecer
agendamento. O replay da UnB cobre o caso com um agendamento.
O corpo original do POST e o ensaio em treinamento seguem sem verificação.

A bancada verificou que o documento e o agendamento vizinho permanecem
no SQLite. Um novo agendamento recebe outro identificador.
[CLI #1175](https://github.com/franklinbaldo/ies/pull/1175) ·
[Bancada #1191](https://github.com/franklinbaldo/ies/pull/1191) ·
[Replay da UnB](https://github.com/franklinbaldo/ies/actions/runs/47896612909) ·
[CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47896622815)

## Agendar publicação

`ies documento agendar-publicacao DOC --data DATA --resumo TEXTO` consulta
o formulário do documento. A confirmação usa o veículo inicial ofertado,
envia um POST e verifica a nova linha na lista de publicações.

O replay da UnB verifica a oferta, o redirecionamento e a releitura. O corpo
original do POST não foi preservado. A bancada verificou o ciclo completo
de agendar, cancelar e reagendar, com novo identificador. Ensaio da CLI em
treinamento `NOT_RUN`.
[CLI #1187](https://github.com/franklinbaldo/ies/pull/1187) ·
[Bancada #1203](https://github.com/franklinbaldo/ies/pull/1203) ·
[Replay UnB](https://github.com/franklinbaldo/ies/actions/runs/47900763909) ·
[CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47897809347/job/146905191283)

## Excluir documento

`ies documento --processo NUP excluir DOC` consulta a oferta de exclusão.
Com `--confirmar`, a CLI confere a ação ativa do documento, envia um GET
e verifica a ausência na árvore relida. O replay da UnB verificou a URL
da oferta e a releitura. A bancada confirmou a preservação dos vizinhos
e a recusa de documentos cancelados ou com ciência registrada. Ensaio da
CLI em treinamento `NOT_RUN`.
[Contrato](../contracts/cli/documento-excluir.md) ·
[PR #1197](https://github.com/franklinbaldo/ies/pull/1197) ·
[Replay UnB](https://github.com/franklinbaldo/ies/actions/runs/47902642896) ·
[CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47905117346/job/146927538418)

## Liberar assinatura externa

`ies documento --processo NUP liberar-assinatura-externa DOC --usuario EMAIL --dias DIAS`
consulta o usuário externo e o remetente da unidade. Com `--confirmar`, a
CLI envia uma liberação e relê a linha ativa pelo ID anunciado no retorno.
A bancada confirmou a escrita única e recusou a liberação para o documento
vizinho sem oferta.

O replay da UFRJ verificou o formulário, a consulta XML, o redirecionamento
e a linha relida. A gravação não preserva o corpo original do POST. Ensaio
da CLI em treinamento `NOT_RUN`.
[Contrato](../contracts/cli/documento-liberar-assinatura-externa.md) ·
[PR #1213](https://github.com/franklinbaldo/ies/pull/1213) ·
[Replay UFRJ](https://github.com/franklinbaldo/ies/actions/runs/47909321956) ·
[Suíte da CLI contra o anti-IES](https://github.com/franklinbaldo/ies/actions/runs/47909681116)

## Cancelar assinatura externa

`ies documento --processo NUP cancelar-assinatura-externa DOC --acesso ID --motivo TEXTO`
confere a oferta da linha antes de confirmar. A confirmação envia um POST
e relê a lista para validar o cancelamento da mesma liberação. A bancada
preservou a liberação vizinha.

O replay da UFRJ verificou a lista, o formulário, o retorno e a data de
cancelamento em duas leituras. A gravação não preserva o corpo original do
POST. Ensaio da CLI em treinamento `NOT_RUN`.
[Contrato](../contracts/cli/documento-cancelar-assinatura-externa.md) ·
[PR #1215](https://github.com/franklinbaldo/ies/pull/1215) ·
[Replay UFRJ](https://github.com/franklinbaldo/ies/actions/runs/47910667743) ·
[Suíte da CLI contra o anti-IES](https://github.com/franklinbaldo/ies/actions/runs/47909681116)

## Incluir um documento interno em vários processos

`ies documento incluir` usa um modelo SEI para gerar um documento público
em cada processo selecionado na caixa resumida da unidade. Informe pelo
menos dois processos distintos. A confirmação envia um POST de geração e
relê cada árvore para conferir o novo documento.

Os replays de Goiás e da UnB conferiram a seleção, a geração e a releitura
de cada destino. A bancada confirmou o lote em dois processos e recusou
um processo fora da caixa. As gravações omitem os corpos dos POSTs. Ensaio
da CLI em treinamento `NOT_RUN`.
[Contrato](../contracts/cli/documento-incluir.md) ·
[PR #1193](https://github.com/franklinbaldo/ies/pull/1193) ·
[Replay Goiás e UnB](https://github.com/franklinbaldo/ies/actions/runs/47910610213) ·
[Suíte da CLI contra o anti-IES](https://github.com/franklinbaldo/ies/actions/runs/47910680443)

## Criar documento relacionado a uma publicação

`ies documento criar-relacionada DOC --processo NUP` consulta a oferta no
documento publicado. O cenário validado usa acesso público e texto inicial
**Nenhum**. Com `--confirmar`, a CLI envia um POST e relê a árvore para
conferir o documento novo e a preservação dos anteriores.

O replay da UnB verificou a oferta, o cadastro, o redirecionamento e a
releitura. A bancada confirmou a criação pelo comando e o SQLite verificou
a gravação conjunta do documento e do vínculo. A captura omite o corpo
original do POST. Ensaio da CLI em treinamento `NOT_RUN`.
[Contrato](../contracts/cli/documento-criar-relacionada.md) ·
[PR #1216](https://github.com/franklinbaldo/ies/pull/1216) ·
[Replay UnB](https://github.com/franklinbaldo/ies/actions/runs/47911481671) ·
[Testes da CLI e SQLite](https://github.com/franklinbaldo/ies/actions/runs/47911575320)
