---
type: CommandContract
title: Alterar e excluir grupo de envio
description: Prévia e confirmação de alteração e exclusão de grupo de envio na unidade ativa
operation: grupo_envio.alterar_excluir
command: ies grupo-envio alterar|excluir ID --confirmar-previa ARQUIVO
effect: write
implementation: full
---

# ies grupo-envio alterar | excluir

Disponíveis para produção após validação nas 6 instalações de treinamento
alcançáveis (`PEN1`–`PEN4`, `UFRJ`, `GO`; `UnB` `NOT_RUN`) e na bancada sintética.

- `ies grupo-envio alterar ID [--nome N] [--descricao D] [--remover ID...] [--adicionar TERMO...] [--confirmar-previa ARQUIVO]`:
  sem `--confirmar-previa`, prepara o plano com leitura da tela de alteração e resolução de novas unidades por autocomplete;
  com `--confirmar-previa`, valida que o estado atual coincide com a prévia aprovada, envia um único POST (`frmGrupoCadastro`, `sbmAlterarGrupoUnidade`) e confere o grupo relido.
- `ies grupo-envio excluir ID [--confirmar-previa ARQUIVO]`:
  sem `--confirmar-previa`, exige catálogo integral e lê o grupo atual;
  com `--confirmar-previa`, valida que o catálogo e o grupo não mudaram, envia um único POST (`frmGrupoUnidadeLista`, `acaoExcluir` no SEI real; `frmGrupoCadastro` na bancada sintética) e confirma ausência no catálogo integral relido.
