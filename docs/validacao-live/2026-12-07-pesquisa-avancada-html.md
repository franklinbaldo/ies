---
type: SEIObservation
title: Respostas integrais e paginação documental em Goiás e no PEN3
description: Captura de treinamento, replay da CLI e verificação do anti-IES
---

# Respostas integrais da pesquisa avançada

Em 7 de dezembro de 2026, Goiás e PEN3 serviram o Controle, o formulário
da pesquisa, os autocompletes aplicáveis e as respostas das consultas.
As cassettes privadas guardam os bytes dos corpos HTTP descomprimidos
com o charset declarado `ISO-8859-1`, além dos corpos dos POSTs. O
replay offline reapresenta esses bytes ao leitor real da CLI por um
proxy TLS local. O pacote privado mantém as respostas integrais.

## Pesquisa de documentos

| Instalação e critérios | Total declarado | Página 1 | Página 2 |
| --- | --- | --- | --- |
| Goiás, `oficio` em gerados por data de geração de 01/01 a 07/12/2026, com os 62 órgãos padrão | 352 | Faixa 1–10, cinco documentos em quatro processos | Faixa 11–20, nenhuma linha de documento |
| Goiás, os mesmos critérios com restrição ao órgão CGE | 60 | Faixa 1–10, dez documentos | Faixa 11–20, dez documentos |
| PEN3 5.0.4, `teste` em gerados | 33 | Faixa 1–10, dez documentos em dez processos | Faixa 11–20, dez documentos em nove processos |

No PEN3, os documentos nas posições 6 e 7 da segunda página
pertencem ao mesmo processo. Nas duas páginas da pesquisa restrita
em Goiás, vinte documentos correspondem a quinze processos. O
anti-IES conserva a ordem e os vínculos com os processos. Os
testes usam identificadores sintéticos.
[POSTs de Goiás](../../tests/aies_documento_buscar_cli/documental_paginada/goias.rs) ·
[POSTs de Goiás com CGE](../../tests/aies_documento_buscar_cli/documental_paginada/goias_cge.rs) ·
[POSTs do PEN3](../../tests/aies_documento_buscar_cli/documental_paginada/pen3.rs) ·
[Testes da CLI contra o anti-IES](../../tests/aies_documento_buscar_cli/documental_paginada.rs)

A consulta de Goiás por data de geração usa a metatag `Data:`.
A CLI publica o valor como `data`. O PEN3 usa `Inclusão:`,
publicada como `inclusao`. As páginas parciais de Goiás preservam
o total e a faixa. A segunda página da consulta com os órgãos
padrão indica dez linhas ausentes.
[Contrato da pesquisa documental](../../contracts/cli/documento-buscar.md)

## Pesquisa de processos

| Instalação | Resultado do replay das respostas originais |
| --- | --- |
| Goiás | Unidade geradora `CGE/GETEC-18153`, 11 processos, dez na primeira página e um na segunda. Assunto `03.07.01.03`, seis processos. |
| PEN3 | Unidade geradora `TESTE`, 89 processos, dez em cada uma das duas primeiras páginas. Assunto `930.a`, nenhum resultado. |

Os POSTs originais da paginação preservam a ordem e os critérios,
omitem o botão e mudam `hdnInicio` para `10`. Os autocompletes de
unidade e assunto coincidem byte a byte. Nos POSTs principais, a CLI
omite controles vazios e padrões inativos. Os critérios efetivos
enviados pela CLI foram conferidos contra as gravações.
[Observação anterior dos POSTs](2026-12-06-pesquisa-avancada-posts.md)

## Integridade e execução

| Pacote privado | Respostas HTTP integrais | SHA-256 |
| --- | --- | --- |
| Goiás | 19, sendo 17 HTML e dois XML | `b068d08c910871e693a5858f552a878a62b69bd0cf7e9528e0ab6e3b76ef5abe` |
| PEN3 | 11 | `ea35c8dcf645d7efd4d9c747c47576f5fa1f7ccee188d7daa72960926a1930c1` |

O replay documental leu as duas páginas originais de cada consulta
com o leitor do commit `36f7ee49`. A variante Windows usada para
esse ensaio restringiu o transporte ao proxy TLS local e deixou os
certificados do Windows intactos.
[Binário de replay](https://github.com/franklinbaldo/ies/actions/runs/47751992421)

A CLI Windows `0a63ca5e` confirmou as duas páginas documentais, as
duas páginas processuais e o zero por assunto no PEN3 de treinamento.
As capturas e os relatórios com dados do SEI ficam em armazenamento privado.
[PR #1030](https://github.com/franklinbaldo/ies/pull/1030)
