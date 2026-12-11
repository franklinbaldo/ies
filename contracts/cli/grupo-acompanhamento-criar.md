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

Se faltar o aceite do POST, o erro conserva a causa e o resultado da
releitura. A CLI informa um ID candidato quando encontra uma única linha
nova com o nome pedido e preserva os grupos anteriores. Confira a lista
antes de repetir a operação. A confirmação exige o 302 esperado.

[Evidências por instalação](../evidencias/grupo_acompanhamento-criar.md)
