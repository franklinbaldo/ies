---
type: CommandContract
title: Consultar o Painel de Controle da unidade
operation: unidade.painel
command: ies unidade painel
effect: read
implementation: partial
---

# Consultar o Painel de Controle da unidade

```sh
ies --json unidade painel
ies --unidade SIGLA unidade painel
```

O IES abre o painel em um GET quando o índice contém o link do cabeçalho
para a mesma instalação, sessão e unidade. Sem esse link, lê o Controle
de Processos e segue a oferta atual em dois GETs. A consulta confere a
unidade identificada na resposta e devolve os quadros, as colunas e as
linhas na ordem publicada. Os contadores saem como texto. Uma linha de
aviso tem um rótulo e a lista de valores vazia.

O JSON inclui a unidade, os quadros e o número de requisições. A CLI
recusa quando o painel pertence a outra unidade ou a página tem uma
estrutura de quadro incompatível.

No terminal, o painel mostra a instalação, a unidade ativa e os avisos
de cada quadro. Para localizar um NUP e abrir o processo, siga os comandos
de recebidos ou gerados no fim do painel.

O [replay de Goiás](../../cassettes/go/unidade-painel-controle-go--501a577214db.md)
usa a oferta e os sete quadros originais. A bancada representa quadros
observados por unidade e cenário. Ensaio da CLI em treinamento `NOT_RUN`.
