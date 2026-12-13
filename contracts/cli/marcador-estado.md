---
type: Contract
title: Desativação e reativação de marcadores
description: Transição de estado de identidade existente com prévia e releitura no SEI real e sintético
---

# `ies marcador desativar|reativar --id ID [--confirmar]` (#880)

Validado ao vivo nas 6 instalações públicas alcançáveis de treinamento
(`pen1`..`pen4`, `ufrj`, `go`) e promovido para produção.

- O catálogo integral (`misto` na bancada ou vista `S`/`N` no SEI real,
  percorrendo todas as páginas quando paginado) identifica ID, nome, cor e
  estado. Prévia e estado já atingido não enviam POST de mutação.
- No SEI real (`hdnMarcadoresFiltro` ou inline em `frmMarcadorLista`), alterna
  para a vista de origem quando necessário, confere a oferta JavaScript
  `acaoDesativar` / `acaoReativar` na linha do ID exato e submete um único POST
  com `hdnInfraItemId=ID`. Na bancada `sei.test`, usa o formulário de estado no
  detalhe de edição.
- Reativação com nome ativo duplicado é recusada. Não remove identidade.
- O 302 sozinho não prova escrita: a CLI relê por GET independente (tratando
  vista `S/N` vazia quando `divInfraAreaTabela` está vazia e
  `hdnInfraNroItens="0"`), confere o estado pedido na vista de destino (em `S/N`),
  nome e cor, e restaura a vista inicial da sessão se alterada. Se faltar o
  aceite depois da tentativa, o erro conserva a causa e orienta conferência antes
  de repetir.
- JSON: unidade, id, estado_anterior, estado_pedido, previa, alterado, requisicoes.

## Evidência e limites

[Desativar](../evidencias/marcador-desativar.md),
[reativar](../evidencias/marcador-reativar.md) e ensaio ao vivo em
[validação live](../../docs/validacao-live/2026-12-12-capacidades-treinamento-producao.md)
(`unb` registrada como `NOT_RUN` por timeout de rede externo).
