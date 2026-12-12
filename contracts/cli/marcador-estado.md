---
type: Contract
title: Desativação e reativação de marcadores da unidade
description: Transição de estado de identidade existente com prévia e releitura
---

# `ies marcador desativar|reativar --id ID [--confirmar]` (#880)

Liberadas para produção (`Escrita::MarcadorDesativar` e
`Escrita::MarcadorReativar`) após ensaios ao vivo em `pen1`, `pen2`, `pen3`,
`pen4`, `ufrj` e `go` (`unb` `NOT_RUN`; ver
[registro vivo](../../docs/validacao-live/2026-12-12-promocao-capacidades-treinamento.md)).

O catálogo publicado (vista S/N no SEI real ou lista mista na bancada)
identifica ID, nome, cor e estado. Prévia e estado já atingido não enviam
POST de mutação (em vista S/N, a consulta à vista oposta restaura a vista
inicial). No SEI real, a confirmação deriva `acaoDesativar` ou `acaoReativar`
de `frmMarcadorLista` (`hdnInfraItemId=ID`); na bancada, envia
`frmMarcadorEstado`. A CLI relê o catálogo por GET independente, verifica
a ausência na vista anterior e a presença na vista destino com o estado
pedido, nome e cor preservados, e restaura o filtro S/N quando necessário
(inclusive quando a vista `N` fica vazia no GET). Se faltar o aceite depois da
tentativa, o erro conserva a causa e o resultado da releitura.
JSON: unidade, id, estado_anterior, estado_pedido, previa, alterado,
requisicoes.

## Evidência e limites

[Desativar](../evidencias/marcador-desativar.md) e
[reativar](../evidencias/marcador-reativar.md) indexam o Todos; o fluxo JS
em `frmMarcadorLista` com filtro persistente S/N foi validado ao vivo nas seis
instalações de treinamento acessíveis.
