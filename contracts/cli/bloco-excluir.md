---
type: CommandContract
title: Excluir bloco de assinatura vazio
description: Prévia e exclusão singular confirmada de bloco de assinatura vazio
operation: bloco.excluir
command: ies bloco excluir BLOCO [--confirmar]
effect: write
implementation: partial
---

# ies bloco excluir BLOCO [--confirmar]

Opera no SEI real (validado em treinamento e liberado em produção) e na bancada
sintética. Exige identidade lexical, estado `Gerado`, oferta singular na linha
(`acaoExcluir` / `bloco_excluir` no SEI real ou oferta sintética) e detalhe
vazio observado. Sem `--confirmar`, apenas leituras. Com `--confirmar`, envia
um POST singular sem seguir Location nem repetir a escrita.

Relê a lista na mesma unidade e consulta o filtro de todos os estados, inclusive
`Concluído`. Apenas ausência em escopo integral confirma a exclusão. Não
exclui bloco com documentos ou vínculos receptores.

JSON: `unidade`, `bloco` (fotografia anterior), `excluido`. Falha não implica
ausência de efeito. Validado ao vivo nas instalações de treinamento
(`docs/validacao-live/2026-12-12-avanco-blocos-documentos.md`).
