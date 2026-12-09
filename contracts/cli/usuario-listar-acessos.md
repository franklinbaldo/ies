---
type: Contract
title: Listar acessos do usuário
description: Consulta da lista de acessos publicada para o titular da sessão
---

# Listar acessos do usuário

Execute `ies usuario listar-acessos` com a sessão do usuário. O comando
consulta o Controle e segue o link assinado da lista com dois GETs na
primeira leitura. Depois que a oferta do Controle fica guardada para a
mesma sessão e unidade, a consulta usa um GET. Se a oferta guardada for
desmentida, o comando volta a consultar o Controle e a lista.

Use `--json` para obter o total declarado e os itens da página. Cada
item inclui `data_hora` no formato em que o SEI a publica,
`navegador` e `ip`. A saída contém o histórico do usuário da sessão.

[Evidências por instalação](../evidencias/usuario-listar_acessos.md)
