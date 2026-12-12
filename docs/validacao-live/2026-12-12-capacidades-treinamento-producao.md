---
type: SEIObservation
title: Avanço de capacidades do IES nas instalações de treinamento e promoção para produção (12/12/2026)
description: Plano e registro vivo dos ensaios nas instalações públicas de treinamento (pen1, pen2, pen3, pen4, ufrj, go; unb em NOT_RUN por timeout de rede) para habilitar e promover capacidades ainda restritas
---

# Validação ao vivo — avanço de capacidades do IES (12/12/2026)

Ensaios nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões `0700` e arquivos `0600` fora do repositório: prévia explícita antes de cada escrita, no máximo um envio mutador por `--confirmar` (sem retry automático) e releitura independente antes da promoção em [src/origem_de_treinamento.rs](../../src/origem_de_treinamento.rs). Nenhum cookie, URL assinada, `infra_hash` ou senha é gravado ou publicado.

## Conectividade inicial das instalações

- `pen1`, `pen2`, `pen3`, `pen4`, `ufrj`, `go`: acessíveis (`HTTP 302` na raiz `/sei`).
- `unb` (`https://sei.treinamento.unb.br/sei`): **`NOT_RUN`** (timeout de conexão HTTPS externo ao IES).

## Capacidades em andamento e lotes promovidos

### Lote 1 — `ies grupo-envio alterar` e `ies grupo-envio excluir` (promovido)

Removida a trava exclusiva da bancada `https://sei.test/sei` mantendo o perfil sintético apenas quando a origem for `https://sei.test/sei`:

- `ies grupo-envio alterar ID [--nome N] [--descricao D] [--adicionar U] [--remover ID] --confirmar`: envia `frmGrupoCadastro` via `sbmAlterarGrupoUnidade` aceitando redirecionamento `302` para `grupo_unidade_listar` com ou sem fragmento `#ID-<id>`, e valida o estado alterado por releitura independente.
- `ies grupo-envio excluir ID --confirmar`: aciona `acaoExcluir` inline publicado em `frmGrupoUnidadeLista` nas instalações reais e valida o desaparecimento da identidade por releitura da lista.

Ciclo descartável executado com prévia + confirmação única + releitura (`obter` e `listar` sem resíduo) em 6 instalações (`unb` em `NOT_RUN` por timeout de rede):

| Instalação | Grupo criado (descartável) | `grupo-envio alterar --confirmar` | Releitura `obter` | `grupo-envio excluir --confirmar` | Resíduo em `listar` |
| --- | --- | --- | --- | --- | --- |
| `pen1` (`TESTE`) | `id=7` | `alterado` | `IES_B1_PEN1_MOD`, membro `110000003` | `excluido` | ausente |
| `pen2` (`TESTE`) | `id=6` | `alterado` | `IES_B1_PEN2_MOD`, membro `110000003` | `excluido` | ausente |
| `pen3` (`TESTE`) | `id=5` | `alterado` | `IES_B1_PEN3_MOD`, membro `110000003` | `excluido` | ausente |
| `pen4` (`TESTE`) | `id=3` | `alterado` | `IES_B1_PEN4_MOD`, membro `110000003` | `excluido` | ausente |
| `ufrj` (`ADCENTRAL`) | `id=30` | `alterado` | `IES_B1_UFRJ_MOD`, membro `110000934` | `excluido` | ausente |
| `go` (`ABC/ABC/ATE-06310`) | `id=1199` | `alterado` | `IES_B1_GO_MOD`, membro `5937` | `excluido` | ausente |
| `unb` | — | `NOT_RUN` (timeout HTTPS) | `NOT_RUN` | `NOT_RUN` | — |

### Próximos lotes

1. **`ies marcador criar|alterar|desativar|reativar|excluir` e `ies marcador listar-processos`**: remover a trava exclusiva de `https://sei.test/sei` (e de `go` em `listar-processos`), validar o ciclo completo com limpeza sem resíduo e promover para produção.
2. **`ies bloco disponibilizar|cancelar-disponibilizacao|concluir|reabrir|excluir|devolver`**: alinhar ações reais do controlador (`bloco_disponibilizar`, `bloco_cancelar_disponibilizacao`, `bloco_concluir`, `bloco_reabrir`, `bloco_excluir`, `bloco_retornar`) e validar o ciclo nas instalações de treinamento.
3. **`ies documento criar --texto-padrao` / `--modelo` e `ies documento criar-relacionada`**: avaliar e validar confirmação de criação com texto inicial e criação relacionada em documento publicado.

