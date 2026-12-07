---
type: SEIObservation
title: POSTs da pesquisa avançada em Goiás e no PEN3
description: Gravações de treinamento, comparação da CLI e reprodução no anti-IES
---

# POSTs da pesquisa avançada em Goiás e no PEN3

Em 6 de dezembro de 2026, o navegador executou as buscas a partir do
formulário do SEI de treinamento. Os pacotes privados guardam o corpo
dos POSTs, o status HTTP e as observações das respostas. Os oráculos
versionados preservam os controles enviados e os totais observados.
As linhas do ambiente de teste usam processos sintéticos.

| Instalação | Filtro | Resposta observada | Requisições da CLI |
| --- | --- | --- | --- |
| Goiás | Unidade geradora `CGE/GETEC-18153` e inclusão de 01/12 a 06/12/2026 | 11 processos. Primeira página com 10 linhas. Segunda com a linha 11. | 4 na primeira página e 5 na segunda |
| Goiás | Assunto `03.07.01.03` e o mesmo intervalo | Seis processos | 4 |
| Goiás | Texto `contrato` em documentos gerados, restrito ao órgão ABC, com data de geração de 01/12 a 06/12/2026 | Aviso de nenhum resultado | 3 |
| PEN3 5.0.4 | Unidade geradora `TESTE` | 89 processos. Faixas 1–10 e 11–20, com dez linhas distintas por página. | 4 na primeira página e 5 na segunda |
| PEN3 5.0.4 | Assunto `930.a` | Aviso de nenhum resultado e assunto preservado no formulário | 4 |

A CLI Windows de `0a63ca5e` conferiu esses sete resultados em treinamento.
Em Goiás, as três listas da CLI preservaram a ordem e as identidades
vistas no navegador. No PEN3, a seleção pela sigla exata `TESTE` foi
confirmada entre três sugestões.
[Build Windows](https://github.com/franklinbaldo/ies/actions/runs/47718775052)

## Corpo e segunda página

O autocomplete de unidade usa o mesmo conjunto de órgãos que a
pesquisa. Goiás envia 62 IDs no seletor padrão. O PEN3 envia `0`.
O POST da segunda página preserva os filtros e a ordem dos campos,
omite `sbmPesquisar` e muda `hdnInicio` de `0` para `10`. Em Goiás,
a última página omite a barra de faixa. A CLI obtém a faixa 11–11
a partir do total da primeira página e da linha da segunda.

O teste da CLI compara os controles efetivos com os POSTs saneados,
incluindo as escolhas de órgão na ordem original e os IDs do
autocomplete. Os formulários originais também enviam campos vazios
e opções padrão que ficam inativas nesses cenários. O simulador usa
a combinação observada de instalação, cenário, unidade da sessão,
órgãos, seleção e datas. Uma combinação ou página sem registro não
serve o aviso de zero.
[Oráculo de Goiás](../../tests/aies_documento_buscar_cli/avancada/goias.rs) ·
[Oráculo do PEN3](../../tests/aies_documento_buscar_cli/avancada/pen3.rs) ·
[POST documental](../../tests/fixtures/pesquisa-avancada-go-documentos-gerados.form) ·
[Testes da CLI](../../tests/aies_documento_buscar_cli/avancada.rs) ·
[PR #1028](https://github.com/franklinbaldo/ies/pull/1028)

Os dois pacotes de captura permanecem no armazenamento local privado.

| Pacote | POSTs HTTP 200 | SHA-256 |
| --- | --- | --- |
| Goiás | 9 | `432f3c348ac3a72aad03790291546fc4b94da495e84d4d1cf7d3752a1516c58a` |
| PEN3 | 5 | `d6dc514841e86a3b40c4c546cbaa0eeec24abc6336c6da25d9d537b48f3c619f` |

O replay offline do leitor com o HTML integral das novas respostas
fica `NOT_RUN`. As gravações preservam projeções das respostas.
O replay focal dos formulários originais do acervo é uma prova separada.
