---
type: Contract
title: Listar grupos de Acompanhamento Especial
description: Consulta da página de grupos de acompanhamento da unidade ativa
---

# Listar grupos de Acompanhamento Especial

Execute `ies unidade listar-grupos-acompanhamento [--pagina N | --todas]` na unidade ativa.
O comando consulta o Controle, abre Acompanhamento Especial e segue
o destino publicado no botão **Listar Grupos**. As três requisições são GETs.

Use `--json` para obter a unidade, o total declarado pelo SEI e o ID
e nome de cada grupo (`pagina_atual` é incluída quando `--pagina N` é
informada). Quando a tabela é paginada pelo SEI, o IES
percorre todas as páginas por `hdnInfraPaginaAtual`, restaura a página
inicial e publica `faixa_observada` cobrindo o intervalo completo; as
operações de cadastro, alteração e exclusão também operam sobre todas as páginas.

A bancada projeta a lista a partir dos grupos semeados no SQLite da unidade.
Os replays originais cobrem uma página com registros em cada instalação.

[Evidências por instalação](../evidencias/unidade-listar_grupos_acompanhamento.md)
