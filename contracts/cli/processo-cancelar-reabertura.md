---
type: Contract
title: Cancelar reabertura programada do processo
description: Prévia e cancelamento confirmado de reabertura programada via lista da unidade
operation: processo.cancelar_reabertura
command: ies processo cancelar-reabertura NUP [--confirmar]
effect: write-process-state
---

# Cancelar reabertura programada do processo

Execute `ies processo cancelar-reabertura NUP [--confirmar]` na unidade ativa.
O comando abre `reabertura_programada_listar` em aba agendadas
(`hdnSinAgendadas=S`), varre as páginas se necessário e localiza a linha única
do processo informado. Sem `--confirmar`, devolve a prévia sem enviar POST;
se não houver reabertura agendada para o processo, devolve `encontrada: false`,
`ja_estava: true`, `alterado: false` sem POST.

Com `--confirmar`, confere a oferta `acaoExcluir` da linha e deriva exatamente
uma submissão `POST reabertura_programada_excluir` com `hdnInfraItemId` e o
`infra_hash` publicado pela página, sem retry. Exige redirecionamento 302 para
`reabertura_programada_listar` (`acao_origem=reabertura_programada_excluir`) —
recusa explícita do SEI falha sem reconciliar — e executa releitura fresca
independente de toda a lista agendada para comprovar a ausência do item antes de
confirmar sucesso.

Validado na bancada CLI (`tests/aies_reaberturas_cli.rs`) e nas instalações de
treinamento alcançáveis (`pen1`–`pen4`, `ufrj`, `go`).
