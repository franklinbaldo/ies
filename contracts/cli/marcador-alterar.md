---
type: Contract
title: Alteração de marcador ativo
description: Prévia GET e alteração de identidade preservada por POST único e releitura no SEI real e sintético
---

# `ies marcador alterar --id ID [--nome N] [--cor C] [--descricao D] [--confirmar]` (#880)

Validado ao vivo nas 6 instalações públicas alcançáveis de treinamento
(`pen1`..`pen4`, `ufrj`, `go`) e promovido para produção.

- Usa sessão existente e unidade ativa, varredura completa do catálogo
  (`misto` ou `S/N`, percorrendo todas as páginas quando paginado) e ID
  decimal publicado de marcador ativo (trocando e restaurando a vista se
  a sessão estiver em `N`). Lê formulário de edição ligado à mesma identidade.
- Campo omitido preserva valor observado; descrição explicitamente vazia limpa
  o campo. `selStaIcone` ignora eventual placeholder `value="null"`. Nome e
  descrição obedecem aos limites da [criação](marcador-criar.md).
- No SEI real, `frmMarcadorCadastro` vincula `hdnIdMarcador` ao ID e mantém
  `hdnStaIcone` atualizado no POST de `marcador_alterar`; na bancada sintética,
  o vínculo ocorre também na action e nos ocultos de snapshot.
- Prévia (três GETs na vista ativa) não escreve. Confirmação sem diferença
  também não escreve.
- Com diferença, deriva uma única submissão do formulário, não segue Location
  nem repete. Exige redirecionamento válido da mesma instalação (`marcador_alterar`
  na bancada ou `marcador_listar` sem fragmento no SEI real) e releitura
  independente de catálogo e detalhe do mesmo ID, com campos finais e estado
  ativo preservados. Em erro após tentativa, conserva causa e orienta consulta
  antes de repetir.
- JSON: unidade, id, nome, codigo_cor, cor, descricao, previa, alterado,
  requisicoes. Só `alterado=true` indica mutação confirmada.

## Evidência e limites

[Card de alteração](../evidencias/marcador-alterar.md) e ensaio ao vivo em
[validação live](../../docs/validacao-live/2026-12-12-capacidades-treinamento-producao.md)
(`unb` registrada como `NOT_RUN` por timeout de rede externo).
