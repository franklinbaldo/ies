---
type: Contract
title: Consultar pontos de controle de um processo
description: Consulta o ponto atual, as opções e o histórico publicados para o processo
---

# Consultar pontos de controle de um processo

```sh
ies --json processo pontos-de-controle NUP
```

A consulta abre o link **Gerenciar Ponto de Controle** publicado na barra do
processo. Na mesma sessão e unidade, pode reutilizar o link assinado de uma
consulta anterior. O IES confere a identidade e a unidade numérica na tela que
recebe. Se a oferta guardada deixar de servir, o IES consulta a árvore para
descobrir o link atual. Para conferir também a sigla exibida, passe
`--unidade SIGLA` antes de `processo`.

Com `--json`, `opcoes` contém os IDs em texto e os rótulos na ordem publicada.
`ponto_atual` contém o ID selecionado ou `null` se o processo estiver sem ponto de
controle. `historico` contém os registros na ordem publicada, com `data_hora`,
`usuario` e `ponto_de_controle`. Se a tela omitir a tabela, `historico` é `null`.
A consulta também retorna `nup`, `id_procedimento`, `unidade` e `requisicoes`.

Quando a barra omite o link, o comando retorna `PontosDeControleNaoOferecidos`.
O replay da UFRJ cobre o ponto selecionado e o histórico após remoção. As cassettes
de treinamento da UnB, de Goiás e do PEN1 ao PEN4 comprovam a ausência da oferta
nas unidades gravadas. [Evidência de processo.pontos_de_controle](../evidencias/processo-pontos_de_controle.md).
