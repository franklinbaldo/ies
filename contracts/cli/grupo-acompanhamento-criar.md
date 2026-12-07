---
type: Contract
title: Criar grupo de Acompanhamento Especial
description: Prévia e criação com releitura do catálogo da unidade ativa
---

# Criar grupo de Acompanhamento Especial

Execute `ies grupo-acompanhamento criar --nome "Triagem"` para conferir
a prévia. A CLI abre o catálogo e o cadastro publicado pelo botão **Novo**.
Para criar, repita o comando com `--confirmar` em uma instalação de
treinamento. O catálogo precisa publicar todos os grupos em uma página.

A CLI envia uma única vez o formulário assinado da unidade ativa. Confere
o ID no redirecionamento e verifica em uma releitura se a linha
criada contém o nome solicitado. Use `--json` para ler a unidade, o
nome, `confirmado` e o ID quando a criação for verificada.

Se a confirmação falhar depois do envio, confira a lista de grupos
antes de repetir a operação.

[Evidências por instalação](../evidencias/grupo_acompanhamento-criar.md)
