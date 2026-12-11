---
type: CommandContract
title: Listar tipos de processo
operation: cadastro.listar
command: ies cadastro listar-tipos-processo
effect: read
implementation: partial
---

# Listar tipos de processo

```sh
ies --json cadastro listar-tipos-processo
ies --unidade SIGLA cadastro listar-tipos-processo
```

O comando abre **Iniciar Processo** na unidade ativa e lista os tipos que
o SEI oferece. Quando a primeira tela exibe apenas os tipos usados, o IES
aplica a opção publicada para exibir todos. Esse filtro pode modificar a
preferência da sessão. A CLI retorna os IDs como texto, com os nomes e a
ordem do catálogo completo. O JSON também inclui unidade, total e requisições.
Uma tela sem opções é recusada como incompleta, mesmo quando traz a
indicação de lista completa.

Com catálogo completo na primeira tela, a consulta faz dois GETs. Se o índice
contiver a oferta do menu para a sessão e unidade e a página confirmar esse
escopo, a consulta faz um GET. Quando a página inicial for parcial, o filtro
**Todos** acrescenta um POST.

No [replay de Goiás](../../cassettes/go/cadastro-listas-go--beb707305040.md),
a primeira tela oferece 270 tipos. O formulário de filtro e a releitura
mostram os mesmos 866 tipos, com as mesmas identidades e ordem. O corpo do
POST original está ausente. A bancada confirma a consulta pelo menu com um
catálogo completo. Ensaio da CLI em treinamento `NOT_RUN`.
