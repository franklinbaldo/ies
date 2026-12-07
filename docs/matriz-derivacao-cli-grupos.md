---
type: Guide
title: Grupos na matriz de capacidades
description: Evidências dos comandos da CLI para administrar grupos
---

# Grupos na matriz de capacidades

Parte da [matriz de capacidades](matriz-derivacao-cli.md).

## Criar grupo de e-mail

`ies grupo-email criar` cadastra o grupo com nome, descrição e membros. A prévia lê a oferta, e a confirmação envia o formulário e relê o grupo pelo ID criado. O replay do PEN3 encontrou os dois membros após o cadastro, e o teste da CLI confirmou as mesmas garantias no anti-IES com SQLite. O corpo do POST original está ausente. Ensaio da CLI em treinamento `NOT_RUN`.

[PR #1133](https://github.com/franklinbaldo/ies/pull/1133) · [Replay do PEN3](https://github.com/franklinbaldo/ies/actions/runs/47859489548) · [Suíte Rust](https://github.com/franklinbaldo/ies/actions/runs/47858429382)

## Criar grupo de Acompanhamento Especial

`ies grupo-acompanhamento criar --nome NOME` prepara o formulário e, com `--confirmar`, relê o catálogo para conferir a linha criada. O teste da CLI confirmou a prévia e a escrita no anti-IES. Os replays do PEN1, de Goiás, da UFRJ e da UnB verificaram a derivação do corpo, o retorno e o catálogo gravados. Ensaio da CLI em treinamento `NOT_RUN`.

[PR #1134](https://github.com/franklinbaldo/ies/pull/1134) · [Replay de quatro instalações](https://github.com/franklinbaldo/ies/actions/runs/47858329952) · [Suíte Rust](https://github.com/franklinbaldo/ies/actions/runs/47858345381)

## Alterar grupo de e-mail

`ies grupo-email alterar ID` substitui os dados e os membros, preserva o ID e relê a composição enviada. O replay do PEN3 confirmou os novos membros no mesmo grupo. A bancada verificou a prévia, a confirmação por POST único e a releitura com a CLI. O corpo do POST original está ausente. Ensaio em treinamento `NOT_RUN`.

[PR #1143](https://github.com/franklinbaldo/ies/pull/1143) · [Replay do PEN3](https://github.com/franklinbaldo/ies/actions/runs/47861661244) · [Suíte Rust](https://github.com/franklinbaldo/ies/actions/runs/47861670238)

## Renomear grupo de Acompanhamento Especial

`ies grupo-acompanhamento alterar` confirma o mesmo ID e relê o nome atualizado no catálogo. Na bancada, a transação preserva as referências dos processos acompanhados ao atualizar o nome. O replay verificou os formulários e o catálogo no PEN1, em Goiás, na UFRJ e na UnB. Ensaio da CLI em treinamento `NOT_RUN`.

[PR #1146](https://github.com/franklinbaldo/ies/pull/1146) · [Replay de quatro instalações](https://github.com/franklinbaldo/ies/actions/runs/47862448752) · [Suíte Rust](https://github.com/franklinbaldo/ies/actions/runs/47862456115)

## Criar grupo de blocos

`ies grupo-bloco criar --nome NOME` mostra o formulário, envia um POST na confirmação e relê o catálogo da unidade. O replay conferiu o aumento de 24 para 25 grupos na UnB, de 10 para 11 em Goiás e de zero para um na UFRJ. A bancada confirmou o grupo novo, a criação a partir de um catálogo vazio e a preservação do catálogo de outra unidade. O corpo original do POST está ausente. Ensaio em treinamento `NOT_RUN`.

[PR #1145](https://github.com/franklinbaldo/ies/pull/1145) · [Replay de três instalações](https://github.com/franklinbaldo/ies/actions/runs/47864734407) · [Suíte Rust](https://github.com/franklinbaldo/ies/actions/runs/47864700753)

## Excluir grupo de e-mail

`ies grupo-email excluir ID` mostra a prévia, envia uma única confirmação e consulta novamente o catálogo. O replay do PEN3 confirmou o catálogo vazio após a exclusão. O teste da CLI confirmou a remoção do grupo e dos membros, além da recusa de repetir a confirmação após a releitura. O corpo original do POST está ausente. Ensaio da CLI em treinamento `NOT_RUN`.

[PR #1152](https://github.com/franklinbaldo/ies/pull/1152) · [Replay do PEN3](https://github.com/franklinbaldo/ies/actions/runs/47866480781) · [Suíte Rust](https://github.com/franklinbaldo/ies/actions/runs/47866480401)

## Excluir grupo de Acompanhamento Especial

`ies grupo-acompanhamento excluir ID` usa a ação individual do catálogo e relê os grupos após a confirmação. O replay do PEN1, de Goiás, da UFRJ e da UnB confirma a remoção com outros grupos presentes. A bancada cobre a exclusão do último grupo, com zero explícito, e a recusa de um grupo que ainda tem processos associados. Ensaio da CLI em treinamento `NOT_RUN`.

[PR #1155](https://github.com/franklinbaldo/ies/pull/1155) · [Replay](https://github.com/franklinbaldo/ies/actions/runs/47867641991) · [Suíte Rust](https://github.com/franklinbaldo/ies/actions/runs/47867666613)

## Renomear grupo de blocos

`ies grupo-bloco alterar ID --nome NOME` confere o ID no formulário, envia uma confirmação e relê o catálogo da unidade. O replay da UnB, de Goiás e da UFRJ comprova o mesmo ID após a alteração. A bancada preserva os demais grupos e separa grupos homônimos de outra unidade. Ensaio da CLI em treinamento `NOT_RUN`.

[PR #1157](https://github.com/franklinbaldo/ies/pull/1157) · [Replay](https://github.com/franklinbaldo/ies/actions/runs/47868252672) · [Suíte Rust](https://github.com/franklinbaldo/ies/actions/runs/47868258383)

## Excluir um grupo de blocos

`ies grupo-bloco excluir ID` localiza o grupo por ID exato no catálogo
integral. Com `--confirmar`, faz um POST para a seleção individual,
confere o redirecionamento e relê o catálogo. A bancada preserva os
outros grupos e evita reutilizar o ID após a exclusão.

O replay da UnB, de Goiás e da UFRJ conferiu o formulário, o aceite e a
releitura. Na UFRJ, o último grupo saiu do catálogo. A gravação não
inclui o corpo original do POST. Ensaio da CLI em treinamento `NOT_RUN`.
[Contrato](../contracts/cli/grupo-bloco-excluir.md) ·
[PR #1163](https://github.com/franklinbaldo/ies/pull/1163) ·
[Replay](https://github.com/franklinbaldo/ies/actions/runs/47875440721) ·
[CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47875454391)

## Excluir grupo de contatos

`ies grupo-contato excluir ID` oferece prévia. A confirmação envia
um POST para a ação publicada na linha de ID exato e relê o catálogo.
O replay verificou seis instalações, incluindo a lista vazia após a
exclusão do último grupo. O acervo omitiu o corpo original do POST.

Na bancada, os grupos vizinhos e os vínculos de outra unidade foram
preservados. O teste também conferiu a sequência de IDs após exclusão.
Ensaio da CLI em treinamento `NOT_RUN`.
[Contrato](../contracts/cli/grupo-contato-excluir.md) ·
[PR #1184](https://github.com/franklinbaldo/ies/pull/1184) ·
[Replay](https://github.com/franklinbaldo/ies/actions/runs/47894031889) ·
[CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47894025842)

## Cadastrar grupo de contatos

`ies grupo-contato criar` abre o cadastro da unidade e resolve um
contato pelo autocomplete. Na bancada, a confirmação envia o formulário
e confere o novo ID no catálogo e os dados na tela de detalhes.

O replay verificou a cadeia em UnB, UFRJ e PEN1 a PEN4. As gravações
preservaram as respostas, com os corpos dos POSTs derivados da oferta.
Na bancada, o cadastro após exclusão usou um ID novo e uma falha parcial
desfez o cadastro. Ensaio da CLI em treinamento `NOT_RUN`.
[Contrato](../contracts/cli/grupo-contato-criar.md) ·
[PR #1192](https://github.com/franklinbaldo/ies/pull/1192) ·
[Replay](https://github.com/franklinbaldo/ies/actions/runs/47899371850) ·
[CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47899148922)

## Alterar grupo de contatos

`ies grupo-contato alterar ID --descricao TEXTO --contato TERMO` prepara
a troca do único contato do grupo. Na bancada, `--confirmar` envia um
POST e confere o mesmo ID lexical, a descrição e o contato na releitura.
O teste SQLite conferiu a reversão da alteração após uma falha na segunda
escrita, com chaves estrangeiras ligadas e desligadas.

O replay verificou seis ciclos de alteração. As gravações preservam as
respostas do formulário e da releitura. Os corpos dos POSTs e o ensaio
da CLI em treinamento seguem `NOT_RUN`.
[Contrato](../contracts/cli/grupo-contato-alterar.md) ·
[PR #1217](https://github.com/franklinbaldo/ies/pull/1217) ·
[Replay](https://github.com/franklinbaldo/ies/actions/runs/47911013858) ·
[Suíte da CLI e SQLite](https://github.com/franklinbaldo/ies/actions/runs/47908453944)
