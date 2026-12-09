---
type: SEIObservation
title: Reuso do link de pesquisa para contato no PEN3
description: Comparação de requisições e saída do autocomplete de contato com e sem oferta no índice local
---

# Reuso do link de pesquisa para contato no PEN3

Em 9 de dezembro de 2026, comparei `ies contato buscar` na mesma sessão
ativa do PEN3 de treinamento. O termo produziu quatro sugestões nas duas
leituras. Unidade e sugestões coincidiram.

| Cenário | HTTP ao SEI | Resultado |
| --- | ---: | --- |
| Índice desligado, sem link guardado | 3 | 4 sugestões |
| Link `protocolo_pesquisar` guardado para a mesma sessão e unidade | 2 | As mesmas 4 sugestões |

Para o segundo cenário, um SQLite novo recebeu a oferta com `ies unidade
atual`; esse GET antecedeu a consulta e não entra na contagem da linha.
As duas consultas usaram o mesmo cookie. Não houve login. As saídas JSON
foram mantidas em arquivo privado e comparadas sem o campo de contagem;
nenhum dado das sugestões foi publicado.

O executável Windows veio do artefato 16284977447, produzido no run
[48302750779](https://github.com/franklinbaldo/ies/actions/runs/48302750779)
no commit `5977f27974797f994a3f2538022e6d14676259a8`. O SHA-256 do
executável local coincide com `ies.exe` extraído do wheel desse artefato:
`40ba1e95a59a24fc7617628c1977952873d0092276752db4a2761cf59172945c6`.
O caminho CLI de catálogo e a implementação compartilhada de pesquisa
nesse commit são iguais aos da `main`.
