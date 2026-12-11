---
type: CommandContract
title: Listar comandos do IES
operation: cli.esquema
command: ies esquema
effect: read
---

# Listar comandos do IES

Use `ies esquema` para listar os comandos de primeiro nível da CLI. Com
`--json`, a saída inclui `comandos` em ordem alfabética, `operacoes`
(cada comando canônico com `comando`, `efeito`, `confirmacao` quando
exigida, `opcoes` não globais ordenadas e `conflitos` com pares
ordenados `[a, b]` quando há exclusões mútuas declaradas no Clap) e
`versao`. A CLI gera a lista a partir do Clap e usa zero requisições ao SEI.
