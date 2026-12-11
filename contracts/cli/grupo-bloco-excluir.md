---
type: Contract
title: Excluir grupo de blocos
description: Exclusão individual com prévia, confirmação na bancada e releitura do catálogo
---

# Excluir grupo de blocos

Use o ID publicado em [listar grupos de blocos](unidade-listar-grupos-bloco.md).
Preserve os zeros à esquerda.

```shell
ies --unidade UNIDADE grupo-bloco excluir ID
```

A prévia confere a oferta individual na linha do grupo e os controles da lista
integral. Informe `--confirmar` na bancada sintética para excluir o grupo.
O IES envia um POST, verifica o 302 e abre o catálogo novamente pelo Controle.
A confirmação exige a ausência do ID pedido e a preservação dos outros grupos.
Se faltar o aceite, o erro informa a causa e o resultado da releitura.
Consulte o catálogo antes de repetir.

Com `--json`, a saída inclui `unidade`, `id_grupo`, `nome`, `confirmado` e
`requisicoes`. A prévia faz três requisições. A confirmação com releitura faz sete.

A bancada preserva o maior ID alocado de cada cenário para que uma criação
posterior nunca reutilize o ID de um grupo excluído.

Consulte a [evidência da exclusão](../evidencias/grupo_bloco-excluir.md).
