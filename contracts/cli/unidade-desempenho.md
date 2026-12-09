---
type: CommandContract
title: Consultar o desempenho dos processos da unidade
operation: unidade.desempenho
command: ies unidade desempenho --de DATA --ate DATA [--concluidos]
effect: read
implementation: partial
---

# Consultar o desempenho dos processos da unidade

```sh
ies --json unidade desempenho --de 2026-11-01 --ate 2026-11-30
ies --unidade SIGLA unidade desempenho --de 01/11/2026 --ate 30/11/2026 --concluidos
```

A consulta usa a unidade ativa. As datas aceitam `AAAA-MM-DD` ou
`DD/MM/AAAA`. A opção `--concluidos` restringe aos processos concluídos.
A CLI segue o link publicado pelo Controle e envia o formulário com a
seleção geral de órgãos e tipos. A consulta usa três requisições, ou duas
com o link válido no índice da mesma sessão e unidade. A CLI confere o
período e o modo devolvidos antes de publicar a tabela.

O JSON inclui `unidade`, `de`, `ate`, `concluidos`, `total` e `itens`.
`total` é o número de tipos publicados na tabela. Cada item contém
`tipo`, `quantidade` e `tempo_medio` conforme a resposta do SEI.

O [replay](https://github.com/franklinbaldo/ies/actions/runs/47887045855)
usa Goiás, UnB e PEN1. A bancada guarda o resultado observado por
instalação, cenário, unidade, período e modo. A ausência de observação
gera erro. Ensaio da CLI em treinamento `NOT_RUN`.
