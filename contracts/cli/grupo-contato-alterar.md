---
type: Contract
title: Alterar grupo de contatos
description: Substituição de um contato e alteração da descrição com releitura do grupo
---

# Alterar grupo de contatos

```shell
ies --unidade UNIDADE grupo-contato alterar 007 --descricao "Nova descrição" --contato "Nome completo"
```

A prévia usa o ID da linha como texto e preserva os zeros à esquerda. O IES
relê os detalhes publicados, abre o link **Alterar** da linha e resolve o
contato pelo autocomplete. O grupo precisa ter um único contato. Informe uma
descrição diferente da atual, com até 250 unidades UTF-16, e selecione outro
contato.

Para confirmar, acrescente `--confirmar`. O IES envia o formulário uma vez, confere
a âncora do 302 e relê o catálogo e os detalhes do mesmo ID. A releitura confere
os IDs e os nomes do catálogo, além da nova descrição e do contato do grupo.
Se a alteração ficar incerta, consulte o grupo antes de repetir.
Se a resposta ao POST falhar, a CLI preserva a causa e informa se a
descrição e o contato conferem na releitura, ou por que a releitura
falhou. A confirmação continua exigindo o redirecionamento esperado.

Com `--json`, a saída inclui `unidade`, `id_grupo`, `nome`,
`descricao_anterior`, `descricao`, `contato_anterior`, `contato`,
`confirmado` e `requisicoes`. A prévia faz cinco requisições, incluindo a
consulta AJAX. A confirmação pela mesma oferta do catálogo faz oito
requisições. Se a oferta deixar de servir, a CLI redescobre o catálogo.

Consulte a [evidência da alteração](../evidencias/grupo_contato-alterar.md).
