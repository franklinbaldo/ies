---
type: CommandContract
title: Criar um texto padrão na unidade
operation: texto_padrao.criar
command: ies texto-padrao criar --nome NOME --conteudo-arquivo ARQUIVO [--descricao TEXTO] [--confirmar]
effect: write
implementation: partial
---

# Criar um texto padrão na unidade

Informe um arquivo UTF-8 com o fragmento HTML. Com uma sessão ativa, execute
a prévia para conferir a oferta da unidade, o formulário e os dados:

```sh
ies texto-padrao criar --nome "Modelo de ofício" --conteudo-arquivo modelo.html
```

Para efetivar o cadastro em uma instalação de treinamento, repita o comando
com `--confirmar`. A CLI envia um POST e relê o catálogo e o detalhe do
novo ID. A confirmação exige o redirecionamento esperado e a releitura
do nome, da descrição e do conteúdo pedidos. Use `--unidade SIGLA` para exigir uma unidade
ativa específica. Use `--descricao` para informar a descrição publicada
na lista.

A opção `--json` inclui a unidade, o nome, a descrição e o tamanho do fragmento
enviado. O ID aparece após a confirmação por releitura. Se faltar o aceite
do POST, o erro conserva a causa e informa o ID candidato quando encontra
um único texto novo com os dados e o HTML pedidos e preserva os itens
anteriores. Confira o texto antes de repetir.

O [ciclo gravado no PEN3](../../cassettes/pen3/texto-padrao-ciclo-pen3--b80d6dae654e.md)
registra o formulário, o redirecionamento e a releitura do texto criado.
O replay deriva um POST do formulário. O corpo do POST original fica fora
da gravação.
