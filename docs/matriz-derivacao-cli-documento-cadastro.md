---
type: Guide
title: Alterações no cadastro de documentos
description: Evidências da alteração cadastral de documento interno (descrição, observações, nome na árvore e nível/hipótese)
---

# Alterações no cadastro de documentos

Parte da [matriz de capacidades](matriz-derivacao-cli.md).

## Alterar propriedades de um documento

`ies documento --processo NUP alterar NUMERO [--descricao TEXTO] [--observacao TEXTO] [--nome-arvore TEXTO] [--nivel publico|restrito [--hipotese-legal ID#NOME]]`
mostra a diferença. Com `--confirmar`, grava os campos pedidos em um único POST
e relê o cadastro do mesmo documento, mantendo tipo e campos não modificados.
Valores iguais aos atuais encerram sem POST (`sem_alteracao`).

O replay de Goiás conferiu o formulário, o redirecionamento e a
releitura. O teste com a CLI e o anti-IES confirmou único POST,
edição combinada, nível restrito via AJAX, retorno a público, releitura
em outra invocação e preservação dos documentos vizinhos. Validado ao
vivo em 2026-12-12 em `pen1`, `pen2`, `pen3`, `pen4`, `ufrj` e `go`
(`unb` `NOT_RUN`); uso em produção liberado.
[Contrato](../contracts/cli/documento-alterar.md) ·
[PR #1166](https://github.com/franklinbaldo/ies/pull/1166) ·
[Replay](https://github.com/franklinbaldo/ies/actions/runs/47883075427) ·
[CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47883094068)
