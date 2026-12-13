---
type: SEIObservation
title: Avanço de capacidades do IES — alteração composta e gestão de grupos em treinamento para produção (13/12/2026)
description: Registro vivo da ampliação de ies processo alterar (múltiplos assuntos/interessados e combinação livre de campos) e ies grupo-envio alterar (--membro), com testes E2E no anti-IES e validação nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb conforme disponibilidade)
---

# Avanço de capacidades do IES — 13/12/2026

Ensaios planejados para as instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando diretórios privados `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, confirmação única (`--confirmar`, sem retry automático) e releitura independente antes da liberação para uso em produção. Nenhum cookie, senha, `infra_hash` ou URL assinada será gravado no repositório.

## Frentes planejadas

1. **`ies processo alterar` com edição cadastral composta e associações múltiplas**:
   - Permitir repetição de `--incluir-assunto`, `--retirar-assunto`, `--incluir-interessado` e `--retirar-interessado`.
   - Permitir combinar livremente `--tipo`, `--especificacao`, `--observacao`, inclusão/retirada de assuntos, inclusão/retirada de interessados e `--nivel` (`--hipotese-legal`) em uma única prévia e uma única gravação (`hdnFlagProcedimentoCadastro=2`, precedida apenas pela recarga de tipo `hdnFlagProcedimentoCadastro=1` quando `--tipo` muda), preservando compatibilidade com saídas existentes de uso singular.
2. **`ies grupo-envio alterar --membro`**:
   - Permitir substituição completa dos membros de um grupo de envio via `--membro` repetível (além de `--adicionar`/`--remover` existentes), mantendo paridade com `ies grupo-contato alterar` e `ies grupo-envio criar`.
3. **Validação ao vivo nas instalações de treinamento e liberação para produção**:
   - Exercitar prévia, `--confirmar` único, releitura independente e limpeza dos processos/grupos descartáveis nas instalações alcançáveis (`pen1..pen4`, `ufrj`, `go`; `unb` `NOT_RUN` se inacessível), corrigindo eventuais divergências reais do SEI e mantendo as escritas liberadas para produção em [`src/origem_de_treinamento.rs`](../../src/origem_de_treinamento.rs).
