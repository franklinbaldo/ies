---
type: Contract
title: Desativação e reativação sintéticas de marcadores
description: Transição de estado de identidade existente com prévia e releitura
---

# `ies marcador desativar|reativar --id ID [--confirmar]` (#880)

Fatia experimental somente em `https://sei.test/sei`. O catálogo misto
integral identifica ID, nome, cor e estado. Prévia e estado já atingido
não enviam POST. A confirmação abre o detalhe de edição publicado para
o mesmo ID, que contém um formulário de estado exclusivamente sintético.
A action vincula ID e unidade; um POST condicional muda somente o estado.
Reativação com nome ativo duplicado é recusada. Não remove identidade.
O 302 sozinho não prova escrita: a CLI relê a lista por GET independente,
confere o estado pedido, nome, cor e demais linhas. Se faltar o aceite depois
da tentativa, o erro conserva a causa e o resultado da releitura.
Confira o marcador antes de repetir.
JSON: unidade, id, estado_anterior, estado_pedido, previa, alterado,
requisicoes. Nominal cinco requisições; prévia/no-op duas.

## Evidência e limites

[Desativar](../evidencias/marcador-desativar.md) e
[reativar](../evidencias/marcador-reativar.md) indexam o Todos; a forma
observada no Todos usa a ação JavaScript da linha da lista, não o
formulário sintético deste candidato. Não há equivalência histórica
comprovada, suporte a filtro persistente, exclusão ou autorização live.
