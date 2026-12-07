---
type: CommandContract
title: Exclusão irreversível de processo
operation: processo.excluir
command: ies processo excluir NUP [--confirmar]
effect: write
implementation: partial
---

# Excluir processo

A prévia consulta o processo, exige oferta explícita e única
`excluirProcesso()` da barra e confere a identidade da tela do nó.
Não executa o GET mutador. A confirmação candidata, restrita às
origens de treinamento já previstas, consulta a tela do nó, confere
a função com confirmação ativa e executa um único GET de exclusão.

A gravação [PEN1](../../cassettes/pen1/processo-excluir-pen1--fc4c8d59a2b2.md)
é a referência. A CLI invalida o par exato NUP/ID e os links de abertura
da identidade; pesquisa de novo pelo NUP na unidade da abertura,
sem índice. Só aceita resposta de envio esperada e ausência explícita
na pesquisa posterior. Ausência é observação na conta e unidade,
não prova de inexistência global. Falha ou divergência não autoriza
repetir automaticamente.

A forma exata da função e a igualdade da URL com o GET original
precisam passar no replay focal. Anti-IES, E2E, replay e treinamento:
NOT_RUN nesta fatia candidata; operação ainda não conta na matriz.
