---
type: CommandContract
title: Alterar um texto padrão da unidade
operation: texto_padrao.alterar
command: ies texto-padrao alterar ID [--nome NOME] [--descricao TEXTO] [--conteudo-arquivo ARQUIVO] [--confirmar]
effect: write
implementation: partial
---

# Alterar um texto padrão da unidade

Informe o ID do texto padrão obtido em `ies unidade listar-textos-padrao` e ao
menos uma alteração (`--nome`, `--descricao` ou `--conteudo-arquivo`). Os
campos omitidos preservam os valores atuais lidos no formulário de alteração.
Se nenhuma diferença efetiva resultar em relação ao estado atual, a CLI recusa
antes de enviar qualquer POST.

```sh
ies texto-padrao alterar 123 --nome "Modelo revisado"
```

A prévia confere a oferta na unidade ativa e lê nome, descrição e HTML atual
do formulário. Em uma instalação de treinamento, repita com `--confirmar`: a
CLI envia um POST, exige o redirecionamento esperado e relê a lista e o detalhe
do mesmo ID para conferir o estado resultante.

Use `--unidade SIGLA` para exigir a unidade ativa indicada. Em JSON, `alvo`
identifica o texto pedido e `id` aparece após a releitura confirmar a
alteração. Se a confirmação falhar ou o retorno divergir, o erro registra a
causa e o resultado da releitura do ID antes de qualquer nova tentativa.

O [ciclo gravado no PEN3](../../cassettes/pen3/texto-padrao-ciclo-pen3--b80d6dae654e.md)
registra o formulário, o envio e a releitura posterior da lista e do conteúdo
alterado. O corpo do POST original fica fora da gravação.
