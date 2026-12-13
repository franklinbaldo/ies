---
type: SEIObservation
title: Avanço e validação ao vivo de capacidades do IES em treinamento para produção (13/12/2026 — prioridade em processo, bloco paginado e catálogos de unidade)
description: Plano de trabalho, investigação ao vivo nas instalações de treinamento, implementação vertical IES/iesei/anti-IES e liberação em produção
---

# Avanço de capacidades do IES — treinamento para produção (13/12/2026)

Ensaios nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando diretórios temporários privados `0700` e arquivos `0600` fora do repositório, prévia explícita antes de cada escrita, único POST por `--confirmar` (sem retry automático) e releitura independente antes da liberação para produção. Nenhum segredo, cookie, `infra_hash` ou URL assinada é gravado no repositório.

## Frentes planejadas

1. **Prioridade legal de processo (`selTipoPrioridade` em `frmProcedimentoCadastro`)**:
   - Ler e publicar `prioridade` em `ies processo NUP --propriedades`.
   - Adicionar `--prioridade VALOR` em `ies processo criar`.
   - Adicionar `--prioridade VALOR | --sem-prioridade` em `ies processo alterar`, combinável com os demais campos.
   - Suporte vertical completo em `ies`, `iesei`, `anti-ies`, contratos e matriz de requisições.
2. **Detalhe de bloco paginado e resolução multipágina (`ies bloco`)**:
   - Adicionar `--pagina N | --todas` em `ies bloco N [--tipo ...]` sobre `frmRelBlocoProtocoloLista` (`tblProtocolosBlocos`).
   - Permitir que a resolução de bloco por número (`resolucao.rs` e `documentos.rs`) percorra páginas seguintes de `frmBlocoLista` quando o bloco não estiver na primeira página, restaurando a página inicial.
   - Suporte no `anti-ies` (`bloco_detalhe.rs` com `infra_paginacao`), contrato e matriz de requisições.
3. **Paginação explícita (`--pagina N | --todas`) nos catálogos remanescentes da unidade**:
   - Expor `--pagina N` (com `pagina_atual` em JSON) e `--todas` em `ies unidade listar-textos-padrao`, `listar-grupos-bloco`, `listar-grupos-acompanhamento` e `listar-grupos-contatos`, mantendo compatibilidade quando omitidos.
4. **Validação ao vivo nas instalações de treinamento e liberação em produção**:
   - Ensaiar cada capacidade em `pen1..pen4`, `ufrj` e `go` (`unb` marcada como `NOT_RUN` se inacessível), com limpeza completa dos registros descartáveis criados e conferência de `src/origem_de_treinamento.rs`.

## Sondagem inicial de conectividade e telas (13/12/2026)

- `pen1`, `pen2`, `pen3`, `pen4`, `ufrj`, `go`: acessíveis (`HTTP 302`).
- `unb`: inacessível (`HTTP 000`).
- `ufrj`: confirmado ao vivo `select#selTipoPrioridade` em `frmProcedimentoCadastro` (`procedimento_alterar`) e estrutura de `frmRelBlocoProtocoloLista` (`rel_bloco_protocolo_listar`).
- `pen1` (`TESTE`): `listar-textos-padrao` (`7`), `listar-grupos-bloco` (`5`), `listar-grupos-contatos` (`1`), `listar-grupos-acompanhamento` (`8`), `listar-grupos-email` (`1`).
- `ufrj` (`PR-P`): `listar-textos-padrao` (`1`), `listar-grupos-bloco` (`2`), `listar-grupos-contatos` (`0`), `listar-grupos-acompanhamento` (`2`), `listar-grupos-email` (`0`).
- `go` (`CGE/GETEC-18153`): `listar-textos-padrao` (`25`), `listar-grupos-bloco` (`0`), `listar-grupos-acompanhamento` (`25`), `listar-grupos-email` (`3`); `listar-grupos-contatos` recusado pelo perfil com `Error: MenuNaoOferecido`.
