---
type: CommandContract
title: Alterar um texto padrão da unidade
operation: texto_padrao.alterar
command: ies texto-padrao alterar ID --nome NOME --conteudo-arquivo ARQUIVO [--descricao TEXTO] [--confirmar]
effect: write
implementation: partial
---

# Alterar um texto padrão da unidade

Encontre o ID textual com `ies unidade listar-textos-padrao`. Informe
o nome e o arquivo UTF-8 com todo o fragmento HTML desejado. Informe
`--descricao` para definir a descrição ou mantenha a descrição vazia
ao omitir a opção.

```sh
ies texto-padrao alterar 007 --nome "Modelo de ofício" \
  --descricao "Versão revisada" --conteudo-arquivo modelo.html
```

A prévia confere se a linha oferece alteração e se o formulário repete o
ID, o nome e a descrição da lista. Após revisar a prévia, repita com
`--confirmar` em uma instalação de treinamento. A CLI envia um POST,
confere o ID do redirecionamento e relê o catálogo e o detalhe. Ela confirma
a alteração quando o mesmo ID contém o nome, a descrição e o HTML pedidos.

Use `--unidade SIGLA` para exigir uma unidade ativa específica. Use
`--json` para obter o ID-alvo, os metadados e, após a releitura, o ID
confirmado. Se a tentativa de envio falhar ou a resposta divergir, o erro
registra a causa e o resultado da releitura do catálogo e do detalhe do
alvo. Confira o texto padrão antes de repetir o comando.

O [ciclo gravado no PEN3](../../cassettes/pen3/texto-padrao-ciclo-pen3--b80d6dae654e.md)
registra o formulário de alteração, o redirecionamento e o detalhe relido.
O replay deriva os campos do formulário. A captura omite o corpo do POST
original.
