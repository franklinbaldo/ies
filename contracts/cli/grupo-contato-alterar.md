---
type: Contract
title: Alterar grupo de contatos
description: Alteração de nome, descrição e/ou membros com releitura do grupo
---

# Alterar grupo de contatos

```shell
ies --unidade UNIDADE grupo-contato alterar 007 [--nome "Novo nome"] [--descricao "Nova descrição"] [--contato "Nome completo"]... [--adicionar "Nome"]... [--remover "Nome|ID"]...
```

A prévia usa o ID da linha como texto e preserva os zeros à esquerda, aceitando
grupos com um ou mais contatos. Exige ao menos uma opção entre `--nome` (até
50 unidades UTF-16), `--descricao` (até 250), `--contato` (repetível, substitui
toda a lista), `--adicionar` (repetível) e `--remover` (repetível por nome ou
ID, preservando ao menos um contato). `--contato` conflita com `--adicionar` e
`--remover`. A prévia exige que haja alteração efetiva em relação ao estado
publicado; quando não há `--contato` nem `--adicionar`, nenhuma consulta AJAX
é enviada.

Para confirmar, acrescente `--confirmar`. O IES envia o formulário uma vez, confere
a âncora do 302 e relê o catálogo e os detalhes do mesmo ID. A releitura confere
os IDs e os nomes do catálogo (incluindo o novo nome do grupo alterado), além da
descrição e do conjunto de contatos. Se a alteração ficar incerta, consulte o
grupo antes de repetir. Se a resposta ao POST falhar, a CLI preserva a causa e
informa se o nome, a descrição e o contato conferem na releitura, ou por que a
releitura falhou. A confirmação continua exigindo o redirecionamento esperado.

Com `--json`, a saída inclui `unidade`, `id_grupo`, `nome_anterior`, `nome`,
`descricao_anterior`, `descricao`, `contatos_anteriores`, `contatos` (além de
`contato_anterior`/`contato` quando unitários), `confirmado` e `requisicoes`.
Sem consultas AJAX, a prévia pela mesma oferta faz quatro requisições (ou cinco
com um contato resolvido); a confirmação acrescenta três requisições. Se a
oferta deixar de servir, a CLI redescobre o catálogo.

Consulte a [evidência da alteração](../evidencias/grupo_contato-alterar.md).
