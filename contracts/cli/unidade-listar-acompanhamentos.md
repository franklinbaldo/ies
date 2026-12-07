---
type: Contract
title: Listar acompanhamentos da unidade
description: Consulta integral da lista de Acompanhamento Especial
---

# Listar acompanhamentos da unidade

Execute `ies unidade listar-acompanhamentos` na unidade ativa. A CLI
abre o Controle e segue o link assinado para Acompanhamento Especial.

Use `--json` para obter a unidade, o total declarado e os itens.
Cada item inclui ID, identificação publicada do processo, usuário, data,
grupo e observação. Se o SEI publicar uma lista vazia, `itens` sai vazio.

Quando há mais páginas, a CLI usa o formulário de navegação da tela por
POST, mantém os critérios servidos e confere o total, a faixa e os IDs
de cada página. Após a leitura completa, restaura a página inicial.
Nesse caso, `faixa_observada` cobre de 1 até o total.
A CLI usa os filtros já publicados na lista da sessão.

A bancada projeta o catálogo da unidade a partir dos acompanhamentos
observados no SQLite. O SQLite sintético fornece processo, grupo e
observação. As células de usuário e data saem vazias nessa bancada.

[Evidências por instalação](../evidencias/unidade-listar_acompanhamentos.md)
