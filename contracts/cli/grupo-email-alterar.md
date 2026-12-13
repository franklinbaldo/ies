---
type: CommandContract
title: Alterar um grupo de e-mail da unidade
operation: grupo_email.alterar
command: ies grupo-email alterar ID [--nome NOME] [--descricao TEXTO] [--membro EMAIL=DESCRICAO] [--adicionar EMAIL=DESCRICAO] [--remover EMAIL] [--confirmar]
effect: write
implementation: partial
---

# Alterar um grupo de e-mail da unidade

Encontre o ID com `ies unidade listar-grupos-email`. Informe ao menos uma
alteração (`--nome`, `--descricao`, `--membro`, `--adicionar` ou `--remover`).
Os campos omitidos preservam o estado lido no formulário do grupo. Se nenhuma
diferença efetiva resultar em relação ao estado atual, a CLI recusa antes de
enviar qualquer POST.

```sh
ies grupo-email alterar 007 --nome "Equipe de ensaio" \
  --adicionar "apoio@example.test=Apoio"
```

Use `--membro EMAIL=DESCRICAO` (repetível) para substituir toda a lista de
membros, ou combine `--adicionar EMAIL=DESCRICAO` e `--remover EMAIL` para
atualizar membros preservando os demais. `--membro` conflita com `--adicionar`
e `--remover`.

A prévia confere a oferta para o ID e lê a identidade e os dados atuais do grupo
no formulário. Depois de revisar a prévia, repita com `--confirmar` em uma
instalação de treinamento. A CLI envia um POST e relê o mesmo ID para conferir
nome, descrição e o conjunto de membros resultante. A confirmação exige o
redirecionamento esperado.

Use `--unidade SIGLA` para exigir a unidade ativa indicada. Em JSON,
`alvo` identifica o grupo e `id` aparece quando a releitura confirma
a alteração. Se a tentativa de envio falhar ou a resposta divergir, o erro
registra a causa e o resultado da releitura do alvo. Confira o grupo antes
de repetir.

O [ciclo gravado no PEN3](../../cassettes/pen3/grupo-email-ciclo-pen3--d8c7dfa800fc.md)
registra a oferta, o formulário e a releitura do grupo com os membros
substituídos. A captura omite o corpo do POST original.
