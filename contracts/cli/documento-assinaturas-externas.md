---
type: Contract
title: Listar liberações de assinatura externa de um documento
description: Leitura autenticada do histórico publicado na barra do documento
---

# Listar liberações de assinatura externa

Use `ies documento assinaturas-externas DOC` com uma sessão SEI configurada.
O comando localiza o documento pela árvore e consulta o link
`assinatura_externa_gerenciar` publicado na sua barra. Confere os IDs do
documento e do processo no link e no formulário retornado.

Na mesma sessão e unidade, o comando pode reutilizar a oferta de uma
consulta anterior. O formulário confirma os IDs e a unidade numérica.
Quando a oferta guardada deixa de servir, o IES procura a oferta atual
na árvore. Para conferir a sigla pela tela de trabalho, passe
`--unidade SIGLA`.

A lista mostra usuário, unidade, liberação, validade, visualização,
utilização e cancelamento. Se o SEI publica o identificador da linha,
a lista inclui o campo `id`. Use esse valor para selecionar a liberação
no [comando de cancelamento](documento-cancelar-assinatura-externa.md).
A CLI compara a contagem do formulário, a
legenda da tabela e a quantidade de linhas. A saída `--json` inclui
também número SEI, processo, total e requisições.

A [gravação da UFRJ](../../cassettes/ufrj/documento-assinatura-externa-ufrj--7e09a1815b35.md)
registra uma liberação antes e depois de um cancelamento. Uma tela
sem total e sem tabela resulta em erro.
