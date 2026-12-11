---
type: Contract
title: Alteração de marcador ativo na bancada sintética
description: Prévia GET e alteração de identidade preservada por POST único e releitura
---

# `ies marcador alterar --id ID [--nome N] [--cor C] [--descricao D] [--confirmar]` (#880)

Fatia experimental, apenas em `https://sei.test/sei`. Origem distinta é
recusada antes de requisições. Não autoriza alteração no SEI real nem
certifica o corpo POST histórico.

- Usa sessão existente e unidade ativa, catálogo misto integral e ID decimal
  publicado de marcador ativo. Lê formulário de edição ligado à mesma identidade.
- Campo omitido preserva valor observado; descrição explicitamente vazia
  limpa o campo. Cor é rótulo da paleta sintética publicada. Nome e descrição
  obedecem aos limites da [criação](marcador-criar.md).
- Prévia (três GETs) não escreve. Confirmação sem diferença também não escreve.
- Action de edição sintética vincula unidade e ID; campos ocultos de snapshot
  preservam nome, código e descrição anteriores. SQL condicional em transação
  Immediate recusa snapshot divergente, unidade trocada, inativo, nome ativo
  duplicado e cor inexistente. Não pretende detectar ABA (valor mudou e voltou).
- Com diferença, deriva uma única submissão do formulário, não segue Location
  nem repete. Exige ID do retorno sintético e releitura independente de catálogo
  e detalhe do mesmo ID, campos finais, estado ativo e projeção das demais
  linhas preservados. Se faltar o aceite depois da tentativa, o erro
  conserva a causa e o resultado da releitura. Confira antes de repetir.
- JSON: unidade, id, nome, codigo_cor, cor, descricao, previa, alterado,
  requisicoes. Só `alterado=true` indica mutação confirmada; prévia e no-op
  não significam mutação. Nominal seis requisições.

## Evidência e limites

[Card de alteração](../evidencias/marcador-alterar.md) indexa observações
do Todos, não confirma o wire integral. A implementação usa hipótese
sintética e não promove os estados de evidência externa. A CI e os E2E
do binário real precisam demonstrar o comportamento no SHA da entrega.
