---
type: Contract
title: Listar grupos de e-mail da unidade
description: Consulta da lista publicada de grupos de e-mail da unidade ativa
---

# Listar grupos de e-mail da unidade

Execute `ies unidade listar-grupos-email [--pagina N | --todas]` na unidade ativa.
O comando consulta o Controle (ou a oferta válida do índice) e segue, por GET,
o link assinado da lista. Com `--pagina N`, navega para a página 1-based via
POST no paginador Infra; com `--todas`, lê todas as páginas em sequência e
restaura a página inicial.

Use `--json` para obter a unidade, o total declarado pelo SEI, a quantidade
de requisições feitas e os grupos da página (além de `pagina_atual` quando
`--pagina` é informada). Cada item inclui ID, nome e descrição. Se a tabela
publicar um intervalo, a saída inclui `faixa_observada`. Se a página
exibir “Nenhum registro encontrado.”, a lista sai vazia.

[Evidências por instalação](../evidencias/unidade-listar_grupos_email.md)
