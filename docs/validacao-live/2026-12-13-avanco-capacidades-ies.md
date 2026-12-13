---
type: SEIObservation
title: Avanço e validação ao vivo de capacidades do IES em treinamento para produção (13/12/2026)
description: Registro vivo da investigação, ampliação de capacidades, validação nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb NOT_RUN por timeout de rede) e liberação para produção
---

# Avanço de capacidades do IES — treinamento para produção (13/12/2026)

Ensaios nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões privadas `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, confirmação única (`--confirmar`, sem retry automático) e releitura independente do efeito antes de liberar uso em produção. Nenhum cookie, senha, `infra_hash` ou URL assinada é registrado no repositório.

## Conectividade inicial das instalações

- `pen1` (`https://sei.orgao1.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 301`).
- `pen2` (`https://sei.orgao2.tramita.processoeletronico.gov.br/sei`): acessível.
- `pen3` (`https://sei.orgao3.tramita.processoeletronico.gov.br/sei`): acessível.
- `pen4` (`https://sei.orgao4.tramita.processoeletronico.gov.br/sei`): acessível.
- `ufrj` (`https://teste.sei.tic.ufrj.br/sei`): acessível (`HTTP 301`).
- `go` (`https://seitreinamento.go.gov.br/sei`): acessível (`HTTP 301`).
- `unb` (`https://sei.treinamento.unb.br/sei`): `NOT_RUN` (timeout externo de conexão HTTPS).

## Frente 1: `ies grupo-contato criar` e `ies grupo-contato alterar` com múltiplos membros e edição parcial

- **Lacuna corrigida**: na `main`, `ies grupo-contato criar` aceitava apenas 1 `--contato`, enquanto `ies grupo-contato alterar` exigia `--descricao` + `--contato` (singular), recusava qualquer grupo real com número de membros diferente de 1 (como o grupo real `1 | proad` no PEN1 com 4 contatos), e não suportava renomear (`--nome`) nem edição incremental (`--adicionar`, `--remover`).
- **Avanço entregue**:
  - `ies grupo-contato criar`: `--contato` agora é repetível sem duplicatas (`valor_da_lupa` com separadores `±`/`¥` e validação por conjunto na releitura).
  - `ies grupo-contato alterar`: aceita grupos com 1 ou mais contatos e suporta `--nome`, `--descricao`, `--contato` (repetível, substituição completa), `--adicionar` (repetível) e `--remover` (repetível por nome ou ID), preservando ao menos um contato, sem chamadas AJAX quando não há contatos novos a resolver.
  - Liberação em produção: `Escrita::GrupoContatoCriar` e `Escrita::GrupoContatoAlterar` já habilitadas em `src/origem_de_treinamento.rs` (`aprovada_em_treinamento() == true`) e comprovadas nas instalações reais.

### Evidência ao vivo (prévia → `--confirmar` único → `grupo-contato obter` → `grupo-contato excluir`)

| Instalação | Unidade | Grupo criado / alterado | Prévia → Confirmação (`criar` 2 contatos) | Prévia → Confirmação (`alterar --nome`) | Prévia → Confirmação (`--remover` + `--adicionar`) | Limpeza (`excluir`) |
| --- | --- | --- | --- | --- | --- | --- |
| `pen1` | `TESTE` | ID `4` (`Ensaio Multi 1213` → `Ensaio Renom 1213`) | OK (`4` → `7` reqs) | OK | OK (`4` → `7` reqs) | OK (`3` reqs) |
| `pen2` | `TESTE` | ID `4` (`Ensaio Multi 1213` → `Ensaio Renom 1213`) | OK (`4` → `7` reqs) | OK (`3` → `6` reqs) | OK (`4` → `7` reqs) | OK (`3` reqs) |
| `pen3` | `TESTE` | ID `8` (`Ensaio Multi 1213` → `Ensaio Renom 1213`) | OK (`4` → `7` reqs) | OK (`3` → `6` reqs) | OK (`4` → `7` reqs) | OK (`3` reqs) |
| `pen4` | `TESTE` | ID `5` (`Ensaio Multi 1213` → `Ensaio Renom 1213`) | OK (`4` → `7` reqs) | OK (`3` → `6` reqs) | OK (`4` → `7` reqs) | OK (`3` reqs) |
| `ufrj` | `PR-P` | ID `6` (`Ensaio Multi 1213` → `Ensaio Renom 1213`) | OK (`4` → `7` reqs) | OK (`3` → `6` reqs) | OK (`4` → `7` reqs) | OK (`3` reqs) |
| `go` | `CGE/GETEC-18153` | — | `MenuNaoOferecido` (menu de Grupos de Contatos não publicado no GO) | — | — | — |
| `unb` | — | — | `NOT_RUN` (timeout externo HTTPS) | — | — | — |

## Frente 2 (em andamento): Paginação e navegação em listas/blocos e ergonomia de `bloco` / `sobrestados`

- Auditar e implementar paginação em `ies unidade sobrestados --pagina N` (`src/unidade_sobrestados.rs`) e seleção explícita `--tipo` / paginação onde aplicável (`ies bloco`), além de validar `processo atribuir`, `unidade listar-lixeira`, `unidade listar-prazos` e `unidade sobrestados` nas instalações acessíveis.
