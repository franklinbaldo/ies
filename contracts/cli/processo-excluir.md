---
type: CommandContract
title: Prévia da exclusão irreversível de processo
operation: processo.excluir
command: ies processo excluir NUP [--confirmar]
effect: write
implementation: partial
---

# Excluir processo

A primeira fatia consulta o processo, exige a oferta explícita e única
`excluirProcesso()` da barra e confere a identidade da tela do nó. A
prévia não executa o GET de exclusão. `--confirmar` ainda recusa antes
de abrir a sessão.

A gravação [PEN1](../../cassettes/pen1/processo-excluir-pen1--fc4c8d59a2b2.md)
é a referência para a próxima fatia: o GET de exclusão é irreversível,
e a pesquisa rápida posterior precisa comprovar a ausência do NUP.
A forma exata do script, a invalidacão do índice e o anti-IES serão
validados antes de habilitar a escrita. Replay e treinamento: NOT_RUN.
