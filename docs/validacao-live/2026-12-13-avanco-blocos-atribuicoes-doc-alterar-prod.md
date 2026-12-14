---
type: SEIObservation
title: Avanço e validação ao vivo de blocos (--grupo/--para/filtros), unidade listar-atribuicoes, documento alterar (interessados/destinatários/assuntos/remetente) e documento enviar-email para produção (13/12/2026)
description: Registro vivo da investigação, implementação em IES/anti-IES/iesei e validação nas instalações públicas de treinamento alcançáveis para liberação em produção
---

# Avanço de capacidades do IES — 13/12/2026

Ensaios planejados e executados nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões efêmeras `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, confirmação única (`--confirmar`, sem retry automático), releitura independente e limpeza completa dos dados descartáveis antes da liberação em produção. Nenhuma credencial, cookie, `infra_hash` ou URL assinada é gravada no repositório.

## Frentes validadas

1. **`ies bloco criar`, `ies bloco alterar` e `ies bloco listar`**:
   - `ies bloco criar`: suporte a `--grupo GRUPO` (`selGrupoBloco`) e `--para DESTINO` repetível (`selUnidades`/`hdnUnidades` em blocos de assinatura e reunião), com conferência na releitura e recusa pré-rede para `--tipo interno --para`.
   - `ies bloco alterar`: suporte a `--grupo GRUPO` (`selGrupoBloco`, incluindo limpeza com `""` ou `"Nenhum"`), combinável com `--para`, `--retirar-para` e `--descricao` em um único `POST`.
   - `ies bloco listar`: filtros `--prioridade`, `--revisao` e `--comentario` (`chkSinPrioridade`, `chkSinRevisao`, `chkSinComentario` em `frmBlocoLista`).
2. **`ies unidade listar-atribuicoes`** (`procedimento_atribuicao_listar`):
   - Novo comando de leitura Web para listar os processos atribuídos na unidade ativa (`[--usuario USUARIO] [--pagina N | --todas]`), com suporte no `anti-ies`/`iesei`, reúso pelo índice e disponibilidade direta em produção.
   - Achado empírico ao vivo: `procedimento_controlar` publica `<a href="...acao=procedimento_atribuicao_listar&...&id_usuario_atribuicao=UID..." title="Atribuído para NOME">SIGLA</a>` por usuário atribuído; `frmProcedimentoAtribuicaoLista` omite `hdnInfraPaginaAtual` quando a tabela cabe em página única (inclusive 76 linhas em `go`), com `tblAtribuicoes` contendo 4 colunas (`['', '&nbsp;', 'Processo', 'Tipo']`).
3. **`ies documento alterar` e `ies documento --com-propriedades`**:
   - Suporte a `--interessado`, `--retirar-interessado`, `--destinatario`, `--retirar-destinatario`, `--assunto`, `--retirar-assunto` e `--remetente` (com `""` limpando o campo), além da projeção desses campos em `ies documento --com-propriedades`.
   - Achados empíricos ao vivo no SEI 4.0, 4.1 e 5.0:
     - Em `frmDocumentoCadastro`, o `<style>` declara `#divDestinatarios {display:none}` por padrão, mas `inicializar()` alterna via JS conforme a ação (`documento_alterar` exibe `divDestinatarios` e oculta `divRemetente`; `documento_alterar_recebido` exibe `divRemetente` e oculta `divDestinatarios`), enquanto `divInteressados` e `divAssuntos` seguem o CSS por tipo de documento. A validação passou a refletir essa regra exata por ação (`DestinatariosSemEdicao` / `RemetenteSemEdicao` / `InteressadosSemEdicao`).
     - Contatos formatados como `"Nome (SIGLA)"` exigem consulta do prefixo sem `" (SIGLA)"` no `contato_auto_completar_contexto_RI1225` quando a string completa não retorna itens, mantendo a correspondência exata e unívoca no rótulo completo devolvido pelo servidor.
     - `conferir_lupas` foi ajustado para sincronizar `hdnInteressados`, `hdnDestinatarios` e `hdnAssuntos` via `valor_da_lupa` no envio, preservando listas preexistentes ao editar outros campos.
4. **`ies documento enviar-email` sem exigir `--processo` obrigatório**:
   - Resolução automática do processo pela árvore quando `--processo` é omitido, mantendo compatibilidade com `--processo NUP`.

## Conectividade inicial das instalações (13/12/2026)

- `pen1`, `pen2`, `pen3`, `pen4`, `ufrj`, `go`: acessíveis (`HTTP 301` na raiz `/sei`; `ies login` `rc=0` em todas as 6).
- `unb`: `NOT_RUN` (timeout de conexão HTTPS externa).

## Resultados ao vivo por instalação

### Frentes 1 e 2 (`ies bloco` e `ies unidade listar-atribuicoes`)

| Instalação | `unidade listar-atribuicoes` (`--usuario`, `--pagina 1`, `--todas`) | `bloco listar --prioridade --revisao --comentario` | `bloco criar --grupo --para` + releitura `bloco N` + `alterar --grupo` + `excluir` |
| --- | --- | --- | --- |
| `pen1` | **PASS** (`ORGAO1`: `14/14` em `--pagina 1` e `--todas`) | **PASS** (`rc=0`) | **PASS** (bloco `138`, grupo `5`, releitura OK, limpeza/reposição OK, excluído) |
| `pen2` | **PASS** (`ORGAO2`: `10/10` em `--pagina 1` e `--todas`) | **PASS** (`rc=0`) | **PASS** (bloco `40`, grupo `5`, releitura OK, limpeza/reposição OK, excluído) |
| `pen3` | **PASS** (`ORGAO3`: `40/40` em `--pagina 1` e `--todas`) | **PASS** (`rc=0`) | **PASS** (bloco `51`, grupo `4`, releitura OK, limpeza/reposição OK, excluído) |
| `pen4` | **PASS** (`ORGAO4`: `3/3` em `--pagina 1` e `--todas`) | **PASS** (`rc=0`) | **PASS** (bloco `42`, destino `TESTE_1_1`, releitura OK, excluído) |
| `ufrj` | **PASS** (`admunid`: `2/2` em `--pagina 1` e `--todas`) | **PASS** (`rc=0`) | **PASS** (bloco `542`, grupo `15`, releitura OK, limpeza/reposição OK, excluído) |
| `go` | **PASS** (`aluno05`: `76/76` em `--pagina 1` e `--todas`) | **PASS** (`rc=0`) | **PASS** (bloco `275445`, grupo `77`, releitura OK, limpeza/reposição OK, excluído) |
| `unb` | `NOT_RUN` (timeout de rede externo) | `NOT_RUN` | `NOT_RUN` |

### Frentes 3 e 4 (`ies documento alterar` / `--com-propriedades` e `documento enviar-email` sem `--processo`)

| Instalação | Processo / Docs de teste | `documento alterar` interno (`--assunto`, `--destinatario`, `--interessado`, noop, `--retirar-*`, `--remetente` recusado) + `--com-propriedades` | `documento alterar` externo (`--remetente`, `--com-propriedades`, `--remetente ""`) | `documento enviar-email` sem `--processo` | Limpeza (`processo concluir`) |
| --- | --- | --- | --- | --- | --- |
| `pen1` | `043761/2026-01`, `043762/2026-46`, `043763/2026-92` | **PASS** (`confirmado`, releitura `--com-propriedades` OK, recusa `RemetenteSemEdicao` OK) | **PASS** (`confirmado`, releitura OK, limpeza `""` OK) | **PASS** (prévia + `--confirmar` `correspondencia: 0012819`, `6` reqs) | **PASS** |
| `pen2` | `98290.000226/2026-34` | **PASS** (`confirmado`, `sem_alteracao` noop, releitura OK, `--retirar-*` OK, `RemetenteSemEdicao`) | **PASS** (`confirmado`, releitura OK, limpeza `""` OK) | **PASS** (prévia `estado: previa`, processo resolvido) | **PASS** |
| `pen3` | `98390.000180/2026-25` | **PASS** (`confirmado`, `sem_alteracao` noop, releitura OK, `--retirar-*` OK, `RemetenteSemEdicao`) | Não testado (`processo juntar` recusado por configuração de upload da unidade) | **PASS** (prévia `estado: previa`, processo resolvido) | **PASS** |
| `pen4` | `98490.000196/2026-18` | **PASS** (`confirmado`, `sem_alteracao` noop, releitura OK, `--retirar-*` OK, `RemetenteSemEdicao`) | **PASS** (`confirmado`, releitura OK, limpeza `""` OK) | **PASS** (prévia `estado: previa`, processo resolvido) | **PASS** |
| `ufrj` | `99079.901927/2026-60` | **PASS** (`confirmado`, `sem_alteracao` noop, releitura OK, `--retirar-*` OK, `RemetenteSemEdicao`) | Não testado (`processo juntar` recusado na unidade) | **PASS** (prévia `estado: previa`, processo resolvido) | **PASS** |
| `go` | `202611867000264` | **PASS** (`--assunto`, `--interessado`, `--destinatario`, `sem_alteracao`, releitura OK, `--retirar-*` OK, `RemetenteSemEdicao`) | **PASS** (`confirmado`, releitura OK, limpeza `""` OK) | **PASS** (prévia `estado: previa`, processo resolvido) | **PASS** |
| `unb` | — | `NOT_RUN` (timeout de rede externo) | `NOT_RUN` | `NOT_RUN` | `N/A` |

## Liberação em produção

Todas as escritas exercitadas (`Escrita::BlocoCriar`, `Escrita::BlocoAlterarDestino`, `Escrita::DocumentoAlterar` e `Escrita::DocumentoEnviarEmail`) já constam aprovadas em `src/origem_de_treinamento.rs::aprovada_em_treinamento()` e seguem liberadas para uso em produção, além do novo comando de leitura `unidade listar-atribuicoes`.
