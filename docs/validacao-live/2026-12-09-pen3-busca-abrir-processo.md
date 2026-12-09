---
type: SEIObservation
title: Reuso do link de um resultado de pesquisa no PEN3
description: Medição da segunda página da busca de processos e da abertura de um resultado na mesma sessão
---

# Reuso do link de um resultado de pesquisa no PEN3

Em 9 de dezembro de 2026, duas versões da CLI Windows usaram a mesma
sessão de treinamento do PEN3. Cada versão começou com um índice vazio.
A CLI buscou processos pelo mesmo filtro de unidade geradora e pediu a
segunda página. Em seguida, abriu o mesmo processo escolhido dessa
página com `--sem-documentos --sem-andamentos --sem-marcadores --sem-propriedades`.

| Etapa | Antes de colher o link | Com o link colhido |
| --- | --- | --- |
| Busca com autocomplete, página 2 | 5 requisições | 5 requisições |
| Abertura até a árvore | 3 pela pesquisa rápida guardada | 2 pelo link guardado na busca |
| Total | 8 | 7 |

As duas buscas devolveram a mesma lista. A abertura confirmou o mesmo
NUP, ID do processo, tipo e unidade. O cookie permaneceu igual e o ensaio
dispensou novo login. O link guardado custou um GET da tela de trabalho e
um GET da árvore. Ele dispensou o POST da pesquisa rápida.

Versão de referência `e5eb6092`, artefato Windows 16285582672.
Versão com reuso `1da2a6df`, artefato Windows 16287833527.
[Build de referência](https://github.com/franklinbaldo/ies/actions/runs/48304994275) ·
[Build com reuso](https://github.com/franklinbaldo/ies/actions/runs/48308677645)
