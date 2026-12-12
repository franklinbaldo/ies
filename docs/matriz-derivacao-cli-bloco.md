---
type: Guide
title: Matriz de derivação da CLI de blocos
description: Cenários de teste e evidências para os leitores de blocos
---

# Matriz — bloco (#256)

| Operação IES | Caso oráculo Todos @323eb01 | Evidência | Resultado |
| --- | --- | --- | --- |
| `bloco listar` | `tests/paginas_reais/menu_blocos.html` e `blocos_lista.py` | `tblBlocos`, cabeçalhos por nome, legenda e linha | cobertura sintética integrada; CI novo NOT_RUN |
| `bloco listar --tipo interno` | `docs/como-o-sei-funciona/15-telas-da-barra/blocos-internos.md` | ação `bloco_interno_listar` | código/teste sintético; live NOT_RUN |
| `bloco listar --tipo reuniao` | `blocos.py` / `bloco_reuniao_listar` | menu observado | código/teste sintético; live NOT_RUN |
| `bloco N` | `tests/paginas_reais/bloco_com_documentos.html` | `tblProtocolosBlocos` | código/teste sintético; replay NOT_RUN |
| Bloco interno | `tests/test_bloco_de_processos_010.py` | Processo sem Documento | teste sintético; live NOT_RUN |
| Falha fechada | `bloco-lista-obter-buscar-*` | número repetido, legenda truncada, URL assinada ambígua | teste sintético; replay NOT_RUN |

Orçamento da leitura de assinatura: lista = **2 GET**; `ies bloco N`
= **3 GET, zero POST**, quando N consta exatamente uma vez na página
consultada. Se N não estiver publicado nessa página, são **2 GET**
e recusa tipada `bloco_nao_encontrado_na_pagina`, sem concluir que N
não existe nas demais páginas.

`ies bloco listar --tipo <assinatura|interno|reuniao> --pagina <N>` usa **2 GET + 1 POST**
único de navegação derivado dos controles de `frmBlocoLista` (preservando
filtros e checkboxes ativos), exigindo faixa coerente e mesmo total. Páginas
fora da oferta recusam antes do POST. Uma página não
registrada no SQLite não é uma página observada vazia. Do mesmo modo,
detalhe não registrado não é detalhe com zero itens observados.

Os testes sintéticos de listagem, segunda página e detalhe já existem
em `tests/aies_bloco_cli.rs` e são executados no CI oficial, mas
**não foram reexecutados nesta revisão documental**. Confronto semântico
bilateral com corpos originais das cassettes: **NOT_RUN**. Treinamento
UnB/GO: **NOT_RUN**, sem novas requisições ao SEI.

## Criar e disponibilizar na unidade geradora

O teste `criar_incluir_destino_e_disponibilizar_sem_semear_id` passou no
commit `3ee4e031396546595f2249282143730f26de5534`. A CLI usa o identificador
devolvido por `bloco criar` para definir o destino, incluir um documento,
executar a prévia e confirmar `bloco disponibilizar`. O teste confere no
mesmo SQLite o estado final do bloco e a preservação dos vizinhos.

O teste cobre a bancada na unidade geradora. O vínculo na receptora
permanece ausente nessa bancada. O replay da sequência completa e o
ensaio correspondente em treinamento seguem `NOT_RUN`.
[PR #1040](https://github.com/franklinbaldo/ies/pull/1040) ·
[CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47775651026)

## Distribuir um bloco novo entre duas unidades

Na bancada, uma rota explícita associa a unidade geradora e o ID do
destino ao cenário receptor antes da criação. A prévia deixa os vínculos
ausentes. A confirmação materializa os vínculos e atualiza as unidades
na mesma transação.

O teste com a CLI passou pela criação, inclusão de documento,
disponibilização, cancelamento, nova disponibilização e devolução do
mesmo bloco. O SQLite começou sem vínculo para aquele bloco. O CI
também confirmou que a rota distingue IDs como `007` e `7` e que a
confirmação recusa cobertura parcial. O replay da sequência integral
e o ensaio em treinamento seguem `NOT_RUN`.
[Contrato](../contracts/cli/bloco-disponibilizar.md) ·
[PR #1055](https://github.com/franklinbaldo/ies/pull/1055) ·
[CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47792965110)

## Excluir bloco de assinatura vazio

Na bancada, `ies bloco excluir BLOCO [--confirmar]` exige um bloco
Gerado com detalhe vazio observado. A confirmação envia um POST de
exclusão e confere a ausência na lista integral com todos os estados.
O teste `criar_excluir_criar_sem_reutilizar_id` verifica também que o
próximo bloco recebe outro número.

As gravações da UFRJ e da UnB mostram a exclusão de um bloco Gerado
vazio e a busca pelo identificador sem resultado após o POST. O
acervo guarda as respostas 302 sem os corpos enviados. A confirmação
da CLI em treinamento segue `NOT_RUN`.
[Cassette da UFRJ](../cassettes/ufrj/bloco-ciclo-ufrj--9119d6015d02.md) ·
[Cassette da UnB](../cassettes/unb/bloco-disponibilizar-unb--e5e244620c3c.md) ·
[Contrato](../contracts/cli/bloco-excluir.md) ·
[PR #1050](https://github.com/franklinbaldo/ies/pull/1050) ·
[CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47782351475)

## Devolver na unidade receptora

O replay original da UFRJ lê o mesmo bloco como Gerado e Disponibilizado
na geradora e como Recebido na receptora. Após o POST de devolução, a
receptora deixa de listar o bloco, preserva os 37 vizinhos na mesma ordem
e devolve uma lista vazia ao filtrar pelo número. A geradora relê o mesmo
bloco como Retornado. O acervo preserva as respostas 302 e as releituras.
Os corpos dos POSTs não constam na gravação.

A confirmação de `ies bloco devolver` continua disponível na bancada.
O ensaio de confirmação da CLI em treinamento segue `NOT_RUN`.
[Cassette da UFRJ](../cassettes/ufrj/bloco-devolver-ufrj--5ec0a808f72d.md) ·
[Teste de replay](../src/bloco/acervo/devolucao.rs) ·
[Contrato](../contracts/cli/bloco-devolver.md)

## Concluir após retorno integral e redistribuir

Na bancada, as duas unidades receptoras devolvem o mesmo bloco antes
de a geradora concluir. A reabertura leva o bloco a Gerado e limpa
somente os vínculos desse bloco. A CLI redistribui o bloco numa
segunda rodada. Os testes também cobrem retorno parcial recusado,
rollback e preservação dos blocos vizinhos.

O replay da UnB cobre a conclusão e a reabertura da gravação
original. O retorno integral de duas receptoras e a redistribuição
seguem `NOT_RUN` em treinamento.
[PR #1065](https://github.com/franklinbaldo/ies/pull/1065) ·
[CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47821038539) ·
[Replay da UnB](https://github.com/franklinbaldo/ies/actions/runs/47821044984)

## Concluir bloco de assinatura

`ies bloco concluir BLOCO [--confirmar]` está integrado para a bancada
sintética. A CLI confirma o estado Gerado na prévia, envia um único POST
mutador e verifica o estado Concluído por releitura. Se o alvo ficar oculto
no filtro inicial, a CLI consulta o filtro Concluído e verifica o mesmo
bloco. O CI Rust passou com ambos os cenários.

O replay da UnB lê o bloco como Gerado antes do POST e como Concluído
ao incluir esse estado no filtro. A gravação guarda o 302 e as
releituras. O corpo enviado está ausente. O ensaio da CLI em
treinamento segue `NOT_RUN`.
[Contrato](../contracts/cli/bloco-concluir.md) ·
[PR #967](https://github.com/franklinbaldo/ies/pull/967) ·
[CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47675321239) ·
[Replay da UnB](../src/bloco/acervo/conclusao.rs)

## Reabrir bloco de assinatura

`ies bloco reabrir BLOCO [--confirmar]` está integrado para a bancada
sintética. A CLI encontra o bloco concluído, envia uma única solicitação de
reabertura e verifica o estado Gerado por releitura. O teste de ponta a
ponta concluiu e reabriu o mesmo bloco, preservando o identificador e os
documentos. Na gravação da UnB, a linha Concluído oferece o GET de
reabertura com o mesmo número. O GET recebe 302 e a lista seguinte
registra o bloco como Gerado. O ensaio da CLI em treinamento segue
`NOT_RUN`.
[Contrato](../contracts/cli/bloco-reabrir.md) ·
[PR #989](https://github.com/franklinbaldo/ies/pull/989) ·
[CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47685540684) ·
[Replay da UnB](../src/bloco/acervo/conclusao.rs)

## Anotar documento no bloco

`ies bloco anotar` oferece prévia e grava ou limpa a anotação
na bancada. A CLI envia um POST e relê a anotação de forma
independente. O replay da UnB conferiu os formulários, as
respostas ao salvar e limpar e as releituras. A captura não
inclui o corpo das requisições POST originais. Ensaio da CLI em
treinamento `NOT_RUN`.
[PR #1091](https://github.com/franklinbaldo/ies/pull/1091) ·
[Replay da UnB](https://github.com/franklinbaldo/ies/actions/runs/47844685800) ·
[Testes HTTP e da CLI](https://github.com/franklinbaldo/ies/actions/runs/47844534126)

## Retirada de documentos do bloco

`ies bloco retirar` mostra a prévia e, com `--confirmar`, remove a associação ao bloco e relê a lista. O teste de CLI na bancada confirma que os documentos continuam no processo e que o bloco vazio é retornado. A gravação da UnB preserva o formulário, o `302` e a releitura após a retirada. O corpo do POST original está ausente. [PR #1116](https://github.com/franklinbaldo/ies/pull/1116) · [Replay da UnB](https://github.com/franklinbaldo/ies/actions/runs/47856872840) · [Suíte Rust](https://github.com/franklinbaldo/ies/actions/runs/47856887516)
