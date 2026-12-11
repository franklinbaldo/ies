---
type: CommandContract
title: Criar um grupo de e-mail da unidade
operation: grupo_email.criar
command: ies grupo-email criar --nome NOME [--descricao TEXTO] [--membro EMAIL=DESCRICAO] [--confirmar]
effect: write
implementation: partial
---

# Criar um grupo de e-mail da unidade

Com uma sessão ativa, informe o nome e, para cada endereço, repita
`--membro EMAIL=DESCRICAO`. Depois do sinal de igual, informe a descrição
do endereço. A opção `--descricao` define a descrição do grupo.

```sh
ies grupo-email criar --nome "Equipe de ensaio" \
  --membro "atendimento@example.test=Atendimento" \
  --membro "apoio@example.test=Apoio"
```

A prévia confere o formulário da unidade ativa. Para efetivar em treinamento,
repita com `--confirmar`. A CLI envia um POST e relê a lista e o detalhe
do novo ID. A confirmação exige o redirecionamento esperado e a releitura
do nome, da descrição e da lista ordenada
de endereços e descrições que você informou.

Use `--unidade SIGLA` para exigir uma unidade ativa específica. Com
`--json`, a resposta traz os metadados e a quantidade de membros. O ID
aparece quando a releitura confirma a criação. Se faltar o aceite do POST,
o erro conserva a causa e informa o ID candidato quando apenas um novo
item tem os dados pedidos e os itens anteriores permanecem. Confira o
grupo antes de repetir.

O [ciclo do PEN3](../../cassettes/pen3/grupo-email-ciclo-pen3--d8c7dfa800fc.md)
registra o formulário, o redirecionamento e a consulta posterior dos
dois membros. O IES deriva os campos do formulário e do script da tabela
de endereços. A captura omite o corpo do POST original.
