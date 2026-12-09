---
type: SEIObservation
title: Reuso dos links de lixeira e sobrestados no PEN3
description: Contagem de GETs e comparação das respostas da CLI em sessão de treinamento
---

# Reuso dos links de lixeira e sobrestados no PEN3

Em 9 de dezembro de 2026, a CLI Windows consultou as duas listas na
mesma sessão do SEI de treinamento. Cada consulta inicial usou um
índice vazio. Depois, em um terceiro índice vazio, `ies unidade atual`
guardou as duas ofertas do Controle. Cada lista foi consultada em outra
invocação com esse índice.

| Comando | GETs com índice vazio | GETs com oferta guardada | Resultado |
| --- | ---: | ---: | --- |
| `ies --json unidade listar-lixeira` | 2 | 1 | 0 itens |
| `ies --json unidade listar-sobrestados` | 2 | 1 | 1 processo |

A comparação do JSON sem a contagem confirmou o mesmo conteúdo e a
mesma unidade para cada comando. O cookie da sessão permaneceu o mesmo
durante o ensaio.

A lixeira vazia veio com formulário da unidade, campo oculto com total
zero e área da tabela sem linhas nem legenda. As capturas com itens
continuam cobertas pelo [replay de lixeira no PEN3 e no PEN4](https://github.com/franklinbaldo/ies/actions/runs/48297751278).
A [lista de sobrestados](https://github.com/franklinbaldo/ies/actions/runs/48297751458)
passou no replay de sete instalações.

O executável veio do commit `76ded18863af1d07da75d158a35143baed9cd354`
e tinha SHA-256
`bf6dd1056f53eebc4d41df8ade1f8bb05110888c9bf6337ade8f4a2b48f47ee3`.
[Build Windows](https://github.com/franklinbaldo/ies/actions/runs/48297751455)
