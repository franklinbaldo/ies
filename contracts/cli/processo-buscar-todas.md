---
type: Contract
title: Leitura completa multipágina de buscas (`--todas`)
description: Comportamento de `ies processo buscar --todas` e `ies documento buscar --todas`
---

# Leitura completa (`--todas`) em `processo buscar` e `documento buscar`

`--todas` é incompatível com `--pagina` e `--continuar` (erro de uso na
CLI). A busca preserva todos os filtros informados (`--tipo`, `--de`,
`--ate`, `--descricao`, `--observacao`, `--interessado`, `--contato`,
`--assunto`, `--orgao-gerador`, `--unidade-geradora`, `--considerar-documentos`,
etc.) desde o primeiro POST.

1. A CLI abre a tela de pesquisa (reaproveitando o link indexado quando
   válido) e envia a primeira página (`pagina = None`).
2. Se o resultado for `sem_resultado`, `unico`/`documento_unico` (302) ou
   uma única página (`faixa.fim == total_declarado`), retorna imediatamente
   sem novos POSTs.
3. Quando `total_declarado > faixa.fim`, calcula o número de páginas a
   partir da faixa inicial (`inicio == 1`) e percorre `2..=paginas`
   em sequência usando a oferta de paginação de cada resposta HTML,
   exigindo estabilidade de `total_declarado`, continuidade exata das
   faixas e conferência dos filtros ecoados em todas as páginas.
4. No JSON, retorna a lista agregada (`processos` ou `documentos`),
   `total_declarado`, `faixa_observada: {inicio: 1, fim: total}`,
   `linhas_ausentes_da_faixa` somado e `requisicoes` total, omitindo
   `continuacao` e `proxima_pagina`.

- Contrato relacionado: [processo buscar](processo-buscar.md) ·
  [documento buscar](documento-buscar.md)
- Validação E2E: [todas.rs](../../tests/aies_documento_buscar_cli/todas.rs)
- Validação ao vivo (13/12/2026): [relatório](../../docs/validacao-live/2026-12-13-avanco-busca-destinos-duplicar-prod.md)
