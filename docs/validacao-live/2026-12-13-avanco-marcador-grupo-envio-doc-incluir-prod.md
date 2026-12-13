---
type: ValidationReport
title: Validação ao vivo — grupo-envio multipágina, marcador --pagina/--todas e documento incluir --bloco
description: Ensaios de leitura, prévia, escrita confirmada, releitura e limpeza em pen1..pen4, ufrj e go (unb em NOT_RUN por timeout de login), habilitando o uso completo em produção
---

# Validação ao vivo — 2026-12-13 (`grupo-envio`, `marcador` e `documento incluir --bloco`)

Ensaio executado contra as instalações públicas de treinamento configuradas em [`origem_de_treinamento.rs`](../../src/origem_de_treinamento.rs), com sessões e índices isolados por instalação, observando: **prévia sem escrita → confirmação única (`--confirmar`) → releitura independente → limpeza completa**. Nenhuma credencial, cookie ou hash de sessão foi registrado.

## Escopo das entregas validadas

1. **`ies grupo-envio`**:
   - Novo `--todas` em `ies grupo-envio listar` (paginando via `Paginador` e restaurando a página inicial da sessão).
   - Resolução multipágina em `obter`, `alterar` (prévia, gravação e releitura) e `excluir` (prévia, remoção e prova de ausência) sem falha de catálogo incompleto quando o grupo alvo está fora da página 1.
2. **`ies marcador`**:
   - Novos `--pagina N` e `--todas` em `ies marcador listar` (incluindo listas de página única sem `hdnInfraPaginaAtual` e respeito/restauração integral do filtro `S`/`N`).
   - Novo `--todas` em `ies marcador listar-processos` (varrendo `recebidos` e/ou `gerados` pelos paginadores próprios da tabela e restaurando o filtro anterior).
   - Resolução e conferência multipágina em `criar`, `alterar`, `desativar`, `reativar` e `excluir`.
3. **`ies documento incluir --bloco <BLOCO>`**:
   - Seleção validada de bloco de assinatura aberto em `selBloco` de `frmDocumentoGeracaoMultiplo`.
   - Correção descoberta ao vivo no PEN1: ao gerar documentos com `--bloco`, o SEI responde com `302 controlador.php?acao=bloco_assinatura_listar` (em vez de `procedimento_controlar`); a CLI (`aceito_com_bloco`) e o simulador `anti-ies` passam a aceitar ambos os redirecionamentos apenas quando `--bloco` é informado.

## Resultados por instalação

| Instalação | `grupo-envio` (`listar --todas` + CRUD) | `marcador` (`listar --todas`, `--inativos --todas`, `--pagina 1/99`, `listar-processos --todas`, CRUD) | `documento incluir --bloco` (prévia + `--confirmar` + releitura em `ies bloco`) | Limpeza |
| :--- | :--- | :--- | :--- | :--- |
| `pen1` | **PASS** (`2/2`; `criar` id `12` → `obter` → `alterar` → `excluir`) | **PASS** (`30` ativos, `3` inativos, `pagina 99` recusada; `listar-processos --todas` em `id=15` `rec=1/ger=1`; CRUD `id=44`) | **PASS** (bloco `126`, docs `0012780`/`0012781` conferidos na árvore e no detalhe do bloco) | Limpo (`bloco retirar` + `documento excluir` + `bloco excluir`; marcador `40` de sonda anterior sem exclusão por histórico no SEI foi desativado via `marcador desativar`) |
| `pen2` | **PASS** (`listar --todas` `5/5`) | **PASS** (`15` ativos, `2` inativos, `pagina 99` recusada) | **PASS** (bloco `32`, docs `0002248`/`0002249` conferidos no bloco) | Limpo |
| `pen3` | **PASS** (`listar --todas` `3/3`) | **PASS** (`2` ativos, `1` inativo, `pagina 99` recusada) | **PASS** (bloco `43`, docs `0001142`/`0001143` conferidos no bloco) | Limpo |
| `pen4` | **PASS** (`listar --todas` `1/1`) | **PASS** (`3` ativos, `1` inativo, `pagina 99` recusada) | **PASS** (bloco `34`, docs `0001000`/`0001001` conferidos no bloco) | Limpo |
| `ufrj` | **PASS** (`0/0` lista vazia + CRUD `id=33`) | **PASS** (`2` ativos, `0` inativos, `pagina 99` recusada; `listar-processos --todas` `id=92` `rec=1/ger=1`; CRUD `id=93`) | **PASS** (bloco `534`, docs `0003289`/`0003290` conferidos no bloco após nova tentativa após falha transitória `Rede` em `533`) | Limpo |
| `go` | **PASS** (`2/2` + CRUD `id=1202`) | **PASS** (`17` ativos, `2` inativos, `pagina 99` recusada; `listar-processos --todas` `id=5822` `rec=11` multipágina + `ger=1`; CRUD `id=6625`) | **PASS** (bloco `275439`, docs `8449059`/`8449080` conferidos no bloco) | Limpo |
| `unb` | `NOT_RUN` | `NOT_RUN` | `NOT_RUN` | `ies login` atingiu timeout externo (20s) no servidor da UnB em todas as tentativas de 2026-12-13 |

## Liberação para produção

Todas as variantes de escrita envolvidas (`GrupoEnvioCriar`, `GrupoEnvioAlterar`, `GrupoEnvioExcluir`, `MarcadorCriar`, `MarcadorAlterar`, `MarcadorDesativar`, `MarcadorReativar`, `MarcadorExcluir` e `DocumentoIncluir`) permanecem com `aprovada_em_treinamento() == true` em [`origem_de_treinamento.rs`](../../src/origem_de_treinamento.rs), ficando totalmente operacionais também em produção a partir da integração desta PR.
