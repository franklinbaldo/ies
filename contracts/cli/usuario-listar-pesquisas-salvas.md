---
type: CommandContract
title: ies usuario listar-pesquisas-salvas
description: Leitura das pesquisas salvas exibidas para o usuário da sessão
---

# ies usuario listar-pesquisas-salvas

O comando abre a tela de pesquisa e segue o seletor publicado pelo botão
de pesquisas salvas. Usa dois GETs quando encontra o link no índice para
a mesma sessão e unidade. Quando precisa descobrir o link no Controle,
usa três GETs. Em caso de mais de uma página ou dados incoerentes, a leitura falha.

Com `--json`, retorna `unidade`, `requisicoes`, `total_declarado` e
`pesquisas`, com `id` textual e `nome` em cada item. A lista vazia exige
o aviso de nenhum registro e contador zero no formulário. A CLI não
seleciona nem executa uma consulta gravada.

## Evidência

O replay usa as respostas originais da UnB e da UFRJ com um registro
e a lista vazia com aviso em Goiás. O teste da CLI em TLS local confere
os mesmos itens nos dois caminhos, contando três GETs sem o link e dois
com o link guardado por `ies unidade atual`. No PEN3 de treinamento,
a CLI listou o mesmo registro com três e dois GETs e reaproveitou a sessão.
[Ensaio no PEN3](https://github.com/franklinbaldo/ies/pull/1255) ·
[Origem das gravações](../evidencias/usuario-listar_pesquisas_salvas.md)
