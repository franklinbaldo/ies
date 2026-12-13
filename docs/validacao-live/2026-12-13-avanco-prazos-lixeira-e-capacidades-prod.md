---
type: SEIObservation
title: Avanço e validação ao vivo de prazos, lixeira, listas e capacidades do IES em treinamento para produção (13/12/2026)
description: Registro vivo da investigação, implementação em IES/anti-IES e validação ao vivo nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb conforme disponibilidade) para ampliar capacidades da CLI e manter uso liberado em produção
---

# Avanço de capacidades do IES — treinamento para produção (13/12/2026)

Ensaios nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões privadas `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, no máximo um envio mutador por `--confirmar` (sem retry automático) e releitura independente antes da liberação para produção. Nenhum cookie, senha, `infra_hash` ou URL assinada é gravado no repositório.

## Frentes planejadas

1. **Paginação e leitura completa em `ies unidade listar-lixeira` e `ies unidade listar-prazos`**:
   - Suporte a `--pagina N` e `--todas` com cobertura verificada pela legenda (`ler_legenda`) e controles `frmLixeiraLista` / `frmControlePrazoLista`, corrigindo a leitura de listas com mais de uma página no SEI real.
2. **Controle de prazo com dias úteis (`ies processo prazo --dias N --dias-uteis`)**:
   - Suporte a `chkSinDiasUteis` na prévia, confirmação única e releitura independente, além de validação ao vivo de criação, alteração e exclusão de prazos em processos descartáveis nas instalações alcançáveis.
3. **Sondagem e avanço de capacidades complementares em treinamento**:
   - Investigar e validar ao vivo outras lacunas concretas observadas nas instalações públicas de treinamento (`pen1..pen4`, `ufrj`, `go`), garantindo suporte no `anti-ies`/`iesei`, testes E2E, contrato em `contracts/cli/`, matriz de requisições e liberação em produção.
