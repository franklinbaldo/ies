---
type: Contract
title: Listar grupos de blocos
description: Consulta da página publicada de grupos de blocos da unidade ativa
---

# Listar grupos de blocos

Execute `ies unidade listar-grupos-bloco` para consultar os grupos publicados
para a unidade ativa. Com `--json`, a saída traz `unidade`,
`total_declarado`, `itens` com `id` e `nome` e `faixa_observada`
quando a legenda a publica. O ID permanece texto.

A operação faz três GETs. Abre o Controle, segue o link dos blocos de
assinatura e usa o botão **Listar Grupos**. Em Goiás a tela publica dois
botões com o mesmo destino assinado. A CLI aceita essa repetição se todos
os botões apontarem para a mesma URL autorizada.

A resposta cobre a página publicada. Se faltarem a tabela, a contagem ou
as identidades, a CLI recusa a leitura. A gravação original de Goiás
demonstra a navegação e listas com 10 e 11 grupos.

[Cassette de Goiás](../../cassettes/go/grupo-bloco-ciclo-go--d36dfa53eaf9.md)
· [Evidências por instalação](../evidencias/unidade-listar_grupos_bloco.md)
