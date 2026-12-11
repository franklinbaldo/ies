---
type: Contract
title: Alterar grupo de blocos
description: Prévia pelo catálogo da unidade e confirmação na bancada para o mesmo ID
---

# Alterar grupo de blocos

Use o ID que aparece em [listar grupos de blocos](unidade-listar-grupos-bloco.md).
Preserve os zeros à esquerda.

```shell
ies --unidade UNIDADE grupo-bloco alterar ID --nome "Novo nome"
```

A prévia abre a edição oferecida na linha do grupo e confere a identidade da
unidade, o ID oculto e o nome anterior. O nome novo aceita até 100 unidades
UTF-16, informa uma mudança visível e precisa ser representável no charset do
formulário servido.

Para confirmar, acrescente `--confirmar` na bancada sintética. O IES envia um POST,
confere a âncora do mesmo grupo no 302 e abre de novo o catálogo pelo Controle.
A confirmação exige o mesmo ID com o novo nome e a preservação dos demais itens.
Se faltar o aceite, o erro informa a causa e o resultado da releitura.
Consulte o catálogo antes de repetir.

Com `--json`, a saída inclui `id_grupo`, `nome_anterior`, `nome`, `unidade`,
`confirmado` e `requisicoes`. A prévia faz quatro requisições. A confirmação
com releitura faz oito.

Consulte a [evidência da alteração](../evidencias/grupo_bloco-alterar.md).
