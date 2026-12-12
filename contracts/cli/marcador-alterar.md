---
type: Contract
title: Alteração de marcador ativo da unidade
description: Prévia GET e alteração de identidade preservada por POST único e releitura
---

# `ies marcador alterar --id ID [--nome N] [--cor C] [--descricao D] [--confirmar]` (#880)

Liberada para produção (`Escrita::MarcadorAlterar`) após ensaios ao vivo
em `pen1`, `pen2`, `pen3`, `pen4`, `ufrj` e `go` (`unb` `NOT_RUN`; ver
[registro vivo](../../docs/validacao-live/2026-12-12-promocao-capacidades-treinamento.md)).

- Usa sessão existente e unidade ativa, catálogo publicado (vista S/N ou mista)
  e ID decimal publicado de marcador ativo. Lê formulário de edição ligado à mesma identidade
  via `id_marcador` na URL de destino ou `hdnIdMarcador` oculto.
- Campo omitido preserva valor observado; descrição explicitamente vazia
  limpa o campo. Cor é rótulo da paleta publicada (ignorando `<option value="null">`).
  Nome e descrição obedecem aos limites da [criação](marcador-criar.md).
- Prévia (sem `--confirmar`) não escreve. Confirmação sem diferença também não escreve.
- Com diferença, deriva uma única submissão do formulário (`frmMarcadorCadastro`),
  não segue Location nem repete. Aceita retorno `marcador_listar` com
  `acao_origem=marcador_alterar#ID-ID` (SEI real) ou `marcador_alterar&id_marcador=ID`
  (bancada) e exige releitura independente de catálogo e detalhe do mesmo ID,
  campos finais, estado ativo e projeção das demais linhas preservados.
- JSON: unidade, id, nome, codigo_cor, cor, descricao, previa, alterado,
  requisicoes. Só `alterado=true` indica mutação confirmada.

## Evidência e limites

[Card de alteração](../evidencias/marcador-alterar.md) indexa observações
do Todos; os ensaios ao vivo confirmaram o fluxo completo nas seis
instalações de treinamento acessíveis.
