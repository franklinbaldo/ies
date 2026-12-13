---
type: Contract
title: Listar grupos de blocos
description: Consulta da página publicada de grupos de blocos da unidade ativa
---

# Listar grupos de blocos

Execute `ies unidade listar-grupos-bloco [--pagina N | --todas]` para consultar os grupos publicados
para a unidade ativa. Sem `--pagina`, percorre todas as páginas (como `--todas`)
e restaura a página inicial; com `--pagina N` (1-based), devolve somente a página
solicitada e inclui `pagina_atual`. Com `--json`, a saída traz `unidade`,
`total_declarado`, `itens` com `id` e `nome` e `faixa_observada`
quando a legenda a publica. O ID permanece texto.

A saída informa `requisicoes`. Com índice vazio, a operação faz três
GETs. Abre o Controle, segue o link dos blocos de assinatura e usa o
botão **Listar Grupos**. Com a oferta da assinatura no índice, faz dois
GETs. Com a oferta dos grupos guardada, faz um GET. O reuso exige a
mesma instalação, geração e unidade, confirmadas pela sigla e pelo
formulário assinado na resposta. Em Goiás, a CLI aceita dois botões
quando os dois publicam o mesmo destino autorizado.

A resposta cobre todas as páginas publicadas quando a lista é paginada por
`hdnInfraPaginaAtual` (restaurando a página inicial). Se faltarem a tabela, a
contagem ou as identidades, a CLI recusa a leitura. A gravação original de
Goiás demonstra a navegação e listas com 10 e 11 grupos.

[Cassette de Goiás](../../cassettes/go/grupo-bloco-ciclo-go--d36dfa53eaf9.md)
· [Evidências por instalação](../evidencias/unidade-listar_grupos_bloco.md)
