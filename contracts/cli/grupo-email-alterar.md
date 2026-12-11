---
type: CommandContract
title: Alterar um grupo de e-mail da unidade
operation: grupo_email.alterar
command: ies grupo-email alterar ID --nome NOME [--descricao TEXTO] [--membro EMAIL=DESCRICAO] [--confirmar]
effect: write
implementation: partial
---

# Alterar um grupo de e-mail da unidade

Encontre o ID com `ies unidade listar-grupos-email`. Informe o nome,
a descrição desejada e toda a lista de membros. Para cada endereço,
repita `--membro EMAIL=DESCRICAO`. Quando você omite a descrição
do grupo ou todos os membros, o comando usa uma descrição ou uma
lista vazia, respectivamente.

```sh
ies grupo-email alterar 007 --nome "Equipe de ensaio" \
  --descricao "Equipe revisada" --membro "apoio@example.test=Apoio"
```

A prévia confere a oferta para o ID e lê a identidade do grupo no
formulário. Depois de revisar a prévia, repita com `--confirmar` em
uma instalação de treinamento. A CLI envia um POST e relê o mesmo
ID para conferir nome, descrição e membros na ordem informada. A
confirmação exige o redirecionamento com o ID esperado.

Use `--unidade SIGLA` para exigir a unidade ativa indicada. Em JSON,
`alvo` identifica o grupo e `id` aparece quando a releitura confirma
a alteração. Se a tentativa de envio falhar ou a resposta divergir, o erro
registra a causa e o resultado da releitura do alvo. Confira o grupo antes
de repetir.

O [ciclo gravado no PEN3](../../cassettes/pen3/grupo-email-ciclo-pen3--d8c7dfa800fc.md)
registra a oferta, o formulário e a releitura do grupo com os membros
substituídos. A captura omite o corpo do POST original.
