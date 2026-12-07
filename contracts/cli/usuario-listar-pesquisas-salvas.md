---
type: CommandContract
title: ies usuario listar-pesquisas-salvas
description: Leitura das pesquisas salvas exibidas para o usuário da sessão
---

# ies usuario listar-pesquisas-salvas

O comando lê o Controle da unidade ativa, abre a tela de pesquisa e segue
o seletor publicado pelo botão de pesquisas salvas. Os três pedidos usam
GET. Em caso de mais de uma página ou dados incoerentes, a leitura falha.

Com `--json`, retorna `unidade`, `requisicoes`, `total_declarado` e
`pesquisas`, com `id` textual e `nome` em cada item. A lista vazia exige
o aviso de nenhum registro e contador zero no formulário. A CLI não
seleciona nem executa uma consulta gravada.

## Evidência

O replay usa as respostas originais da UnB e da UFRJ com um registro
e a lista vazia com aviso em Goiás. O teste da CLI em TLS local confere a
ordem das três leituras e os zeros iniciais no ID. O ensaio da CLI em
treinamento fica `NOT_RUN`.
[Origem das gravações](../evidencias/usuario-listar_pesquisas_salvas.md)
