---
type: Contract
title: Listar grupos de e-mail da unidade
description: Consulta da lista publicada de grupos de e-mail da unidade ativa
---

# Listar grupos de e-mail da unidade

Execute `ies unidade listar-grupos-email` na unidade ativa. O comando
consulta o Controle e segue, por GET, o link assinado da lista.

Use `--json` para obter a unidade, o total declarado pelo SEI, a quantidade
de requisições feitas e os grupos da página. Cada item inclui ID, nome e descrição. Se a tabela
publicar um intervalo, a saída inclui `faixa_observada`. Se a página
exibir “Nenhum registro encontrado.”, a lista sai vazia.

[Evidências por instalação](../evidencias/unidade-listar_grupos_email.md)
