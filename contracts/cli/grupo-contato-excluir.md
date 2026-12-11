---
type: Contract
title: Excluir grupo de contatos
description: Seleção individual pelo ID com prévia e releitura do catálogo na bancada
---

# Excluir grupo de contatos

Use o ID que aparece em [listar grupos de contatos](unidade-listar-grupos-contatos.md).
Preserve os zeros à esquerda.

```shell
ies --unidade UNIDADE grupo-contato excluir ID
```

A prévia confere a oferta de exclusão individual publicada na linha e a
seleção da lista. Para excluir o grupo na bancada sintética, acrescente
`--confirmar`. O IES confere o 302 e relê o catálogo pela oferta original.
A confirmação exige a ausência do ID pedido e preserva os demais grupos.
Se faltar o aceite do POST, o erro informa a causa e o resultado da
releitura. Consulte o catálogo antes de repetir.

Após a exclusão do único grupo, a conferência aceita a estrutura vazia
publicada pelo SEI, com o formulário e os comandos assinados da unidade.
A bancada também remove os vínculos dos contatos ao grupo excluído.

Com `--json`, a saída inclui `unidade`, `id_grupo`, `nome`, `confirmado` e
`requisicoes`. A prévia a frio faz duas requisições. A confirmação faz
quatro quando a oferta original serve à releitura.

Consulte a [evidência da exclusão](../evidencias/grupo_contato-excluir.md).
