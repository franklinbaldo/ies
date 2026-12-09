---
type: SEIObservation
title: Lista vazia de prazos no PEN3
description: Marcadores estruturais do catálogo servido sem tabela
---

# Lista vazia de prazos no PEN3

Em 9 de dezembro de 2026, a sessão de treinamento do PEN3 serviu o
Controle e a lista de prazos em dois GETs. A lista publicou a unidade e
um formulário frmControlePrazoLista com a ação assinada do
mesmo sistema e unidade. A área divInfraAreaTabela estava vazia,
sem elementos ou texto, e a resposta não continha tabela.

| Campo oculto | Valor |
| --- | --- |
| hdnInfraTipoPagina | 1 |
| hdnInfraNroItens | 0 |
| hdnInfraItemId | Vazio |
| hdnInfraItens | Vazio |
| hdnInfraItensSelecionados | Vazio |

A versão 1da2a6df da CLI recusou a tela com o erro
**Tabela de prazos ausente**. O teste do leitor reproduz a estrutura
acima e verifica que uma área preenchida ou um contador ausente ou
divergente continua sendo recusado.

## Medição pela CLI

No PEN3 de treinamento, o comando `ies unidade listar-prazos`
retornou o mesmo catálogo vazio na mesma sessão com o wheel Windows do
commit `a9855c65d4cd8293d162446d647a743d1484bbec`. A CLI fez dois GETs
sem a oferta no índice e um GET com a oferta já guardada. O JSON coincidiu
nos dois casos, descontado o campo `requisicoes`.
[Artefato Windows 16292398451](https://github.com/franklinbaldo/ies/actions/runs/48317070671/artifacts/16292398451)
· [Replay focal](https://github.com/franklinbaldo/ies/actions/runs/48317071017)
