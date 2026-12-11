---
type: Contract
title: Criar grupo de contatos
description: Cadastro com um contato existente, confirmação na bancada e releitura pelo ID
---

# Criar grupo de contatos

```shell
ies --unidade UNIDADE grupo-contato criar --nome "Grupo" --descricao "Descrição" --contato "Nome completo"
```

A prévia abre o cadastro oferecido no catálogo e resolve um contato existente
pelo autocomplete. Use o nome completo ou o rótulo com a sigla exibida na
sugestão. Quando a consulta oferece mais de uma correspondência, use o rótulo
completo para identificar o contato. O nome do grupo aceita 50 unidades UTF-16,
e a descrição opcional aceita 250.

Na bancada, acrescente `--confirmar`. O IES confere o ID e a âncora do 302,
relê o catálogo e confere o nome, a descrição e o contato na consulta do
mesmo grupo. O catálogo mantém a sequência de IDs após exclusões.

Se faltar o aceite do POST, o erro conserva a causa. Quando a releitura
encontra um único ID novo, preserva os demais grupos e confere os dados
pedidos, o erro informa o ID como candidato. Consulte o grupo antes de
repetir. A confirmação exige o 302 esperado.

Com `--json`, a saída inclui `unidade`, `id_grupo`, `nome`, `descricao`,
`contato`, `confirmado` e `requisicoes`. A prévia faz quatro requisições,
incluindo a consulta AJAX. A confirmação com a mesma oferta do catálogo
faz sete requisições, assim como a tentativa sem aceite que encontra um
candidato com detalhes conferidos.

Consulte a [evidência da criação](../evidencias/grupo_contato-criar.md).
