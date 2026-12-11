---
type: Contract
title: Alterar grupo de Acompanhamento Especial
description: Renomeação com prévia e releitura do catálogo da unidade ativa
---

# Alterar grupo de Acompanhamento Especial

Execute `ies grupo-acompanhamento alterar GRUPO --nome "Triagem"` para
ver a prévia. Informe o ID ou o nome completo. Se mais de um grupo
corresponder ao nome, use o ID.

Repita com `--confirmar` em uma instalação de treinamento para salvar.
A CLI abre o formulário da linha, confere o ID e o nome atual e envia
um único POST. Ela confere no catálogo relido o novo nome do mesmo ID.
A confirmação exige o redirecionamento esperado e o catálogo completo
em uma página.

Use `--json` para ler `unidade`, `nome_anterior`, `nome`,
`confirmado` e, na alteração verificada, o `id`. Se o grupo já tiver
o nome solicitado, a CLI encerra após consultar o catálogo.

Se a tentativa de envio falhar ou a resposta divergir, o erro conserva
a causa e informa o resultado da releitura do nome no catálogo.
Confira o grupo antes de repetir a operação.

[Evidências por instalação](../evidencias/grupo_acompanhamento-alterar.md)
