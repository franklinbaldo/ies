---
type: CommandContract
title: Consultar acessos externos de um processo
operation: processo.acessos_externos
command: ies processo acessos-externos NUP
effect: read
implementation: partial
---

# Consultar acessos externos de um processo

Execute `ies processo acessos-externos NUP` para ler as
disponibilizações publicadas pela barra do processo. A leitura exige
uma sessão válida e a oferta do próprio processo. Use `--unidade SIGLA`
para conferir a unidade ativa.

Na mesma sessão e unidade, o IES pode reutilizar o link assinado da lista.
A resposta deve confirmar o processo e a unidade numérica. Se a oferta
deixar de servir, o IES procura o link atual na árvore do processo.

Com `--json`, cada item traz o ID, o destinatário, o e-mail quando
publicado, a unidade que disponibilizou o acesso, a validade e os
dados de visualização e cancelamento. Uma observação vazia resulta
em zero itens.

A [cassette de Goiás](../../cassettes/go/processo-acesso-externo-go--34dedaf86d52.md)
mostra a lista vazia, uma disponibilização vigente e a mesma
disponibilização depois do cancelamento. A bancada usa dados
sintéticos, restritos à unidade ativa. Ensaio em treinamento
`NOT_RUN`.
