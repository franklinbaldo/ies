---
type: CommandContract
title: Cancelar acesso externo de um processo
operation: processo.cancelar_acesso_externo
command: ies processo cancelar-acesso-externo NUP --acesso ID --motivo TEXTO [--confirmar]
effect: write
implementation: partial
---

# Cancelar acesso externo de um processo

Use o ID publicado por `ies processo acessos-externos NUP` e informe
o motivo. A prévia confere a linha ativa e o formulário de
cancelamento oferecido pelo SEI.

Com `--confirmar` em uma instalação de treinamento, a CLI envia um
POST e relê a lista pelo link de consulta. O resultado confirma o
cancelamento quando a mesma linha apresenta a data de cancelamento
e os demais acessos permanecem iguais.

Se a releitura falhar ou a linha ficar inconsistente, o resultado
fica incerto. Consulte o estado do acesso antes de tentar de novo.

A [cassette de Goiás](../../cassettes/go/processo-acesso-externo-go--34dedaf86d52.md)
registra o modal, o retorno HTTP 200 e a releitura. O corpo da
requisição original está ausente. A bancada usa dados sintéticos.
Ensaio da CLI em treinamento `NOT_RUN`.
