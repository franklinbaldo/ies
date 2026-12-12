---
type: SEIObservation
title: Avanço e promoção de capacidades de blocos e criação documental em treinamento (12/12/2026)
description: Resultado dos ensaios nas instalações públicas de treinamento (PEN1..PEN4, UFRJ 4.1.5, GO 5.0.3) e habilitação em produção de blocos e criação documental com --texto-padrao e --modelo
---

# Avanço e promoção de capacidades — blocos e criação documental (12/12/2026)

Ensaios realizados em 12/12/2026 nas instalações públicas de treinamento de [credenciais públicas](../interfaces/credenciais-de-treinamento.md) (`pen1`, `pen2`, `pen3`, `pen4`, `ufrj`, `go`), com sessões descartáveis `0700`/`0600` fora do repositório, prévia explícita antes de cada escrita, confirmação única `--confirmar` sem retry automático e releitura independente do efeito. `unb` apresentou timeout TCP/HTTPS e ficou `NOT_RUN`.

## Matriz de validação em treinamento

| Capacidade | PEN1 (5.0.4) | PEN2 (5.0.4) | PEN3 (5.0.4) | PEN4 (5.0.4) | UFRJ (4.1.5) | GO (5.0.3) | UnB | Promoção |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `bloco excluir` | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN | **Produção** |
| `bloco concluir` | PASS | PASS | PASS | PASS | PASS (incl. `Retornado`) | PASS | NOT_RUN | **Produção** |
| `bloco reabrir` | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN | **Produção** |
| `bloco disponibilizar` | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN | **Produção** |
| `bloco cancelar-disponibilizacao` | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN | **Produção** |
| `bloco devolver` | NOT_RUN (1 unidade) | NOT_RUN (1 unidade) | NOT_RUN (1 unidade) | NOT_RUN (1 unidade) | PASS (`CAXIAS`→`PR-P`) | NOT_RUN (destino fora de escopo) | NOT_RUN | **Produção** |
| `bloco incluir --processo` | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN | **Produção** |
| `documento criar --texto-padrao --confirmar` | PASS (`GQ`) | PASS (`TESTES` e `reserva de espaço`) | PASS (`123`) | PASS (`Comunicação`) | PASS (`solicitar afastamento de servidor`) | PASS (`ASSINATURA`) | NOT_RUN | **Produção** |
| `documento criar --modelo --confirmar` | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN | **Produção** |
| `documento criar-relacionada --confirmar` | NOT_RUN | NOT_RUN | NOT_RUN | NOT_RUN | NOT_RUN | NOT_RUN | NOT_RUN | **Mantida em treinamento** |

### Nota sobre `documento criar-relacionada`

Nenhuma das 6 instalações acessíveis possui veículo de publicação configurado ou documento publicado acessível para exercer `publicacao_gerar_relacionada` (`agendar-publicacao` não é oferecido na barra dos documentos criados no treinamento). Por ausência de execução live comprovada em treinamento, `Escrita::DocumentoCriarRelacionada` permanece `false` (`--confirmar` restrito às origens autorizadas de treinamento).

## Descobertas de paridade com o SEI real (4.1.5 / 5.0.3 / 5.0.4)

1. **Ações de linha da lista de assinatura (`frmBlocoLista`)**:
   - No SEI real, `acaoExcluir`, `acaoConcluir`, `acaoDisponibilizar`, `acaoCancelarDisponibilizacao` e `acaoRetornarBloco` são `<a onclick="...">` **sem `href`**, cuja URL (`bloco_excluir`, `bloco_concluir`, `bloco_disponibilizar`, `bloco_cancelar_disponibilizacao`, `bloco_retornar`) vem exclusivamente do `<script>` inline em `frmBlocoLista.action`. Todas executam POST direto de `frmBlocoLista` (sem página intermediária) e respondem `302` para `bloco_assinatura_listar` com `acao_origem` explícita e parâmetros `infra_sistema`/`infra_unidade_atual`/`infra_hash`.
   - `bloco_reabrir` é publicado em linhas `Concluído` como `<a href="controlador.php?acao=bloco_reabrir&...&infra_sistema=...&infra_unidade_atual=...&infra_hash=...">`.
   - Filtros de estado salvos na sessão PHP (`chkSinEstadoDisponibilizado`, `chkSinEstadoRecebido`, `chkSinEstadoConcluido`) podem ocultar blocos alvo ou pós-mutação na listagem padrão; a leitura e a releitura consultam o filtro completo quando o alvo não consta da vista padrão.
   - Em linhas `Disponibilizado`, o SEI real omite o link `bloco_assinatura_alterar`, então o cadastro passa a ser lido no estado `Gerado` (prévia de disponibilização e releitura do cancelamento) e opcional na foto `Disponibilizado`.
2. **Inclusão processual em blocos (`bloco_selecionar_processo` / `frmVisualizar`)**:
   - Na lupa `bloco_selecionar_processo`, o controle `<input type="radio">` real usa `name="chkInfraItem"` (e não `rdoBloco`).
   - Em `arvore_visualizar`, `objLupaBloco` e `objLupaBloco.finalizarSelecao` ficam declarados dentro de `function inicializar()` (`profundidade <= 1`).
3. **Criação documental (`--texto-padrao` e `--modelo`)**:
   - `txtProtocoloDocumentoTextoBase` no SEI 5.0.4 (`pen1`) é servido sem atributo `maxlength`; o leitor passa a tratar `maxlength` como opcional.
   - Em `texto_padrao_auto_completar` (`pen2`, `pen4`), o SEI real pode devolver XML vazio para busca com acentuação direta (`Comunicação`, `reserva de espaço`); quando o literal retorna `NaoOferecido`, uma segunda consulta AJAX envia o termo sem diacríticos mantendo comparação exata (`descricao == nome`).
   - No POST de `frmDocumentoCadastro`, `--texto-padrao` envia `rdoTextoInicial=T`, `txtTextoPadrao` e `hdnIdTextoPadrao`; `--modelo` envia `rdoTextoInicial=D` e `txtProtocoloDocumentoTextoBase`. Cópias geradas em `pen1` (`0012668` por `--texto-padrao` e `0012669` por `--modelo`) comprovaram herança idêntica do corpo do texto padrão.

## Higiene e descarte após ensaios

Blocos de assinatura temporários e documentos temporários criados para teste foram excluídos onde a exclusão é oferecida (`bloco excluir --confirmar` e `documento excluir --confirmar`). A pasta temporária de sessões `/tmp/ies-live` e a pasta de trabalho `/tmp/ies-live-work` foram removidas antes da integração.
