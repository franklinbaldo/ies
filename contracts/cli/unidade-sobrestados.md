---
type: CommandContract
title: Processos sobrestados da unidade
operation: unidade.listar_sobrestados
command: ies unidade sobrestados
effect: read
implementation: partial
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
---

# Processos sobrestados da unidade

Para consultar os processos sobrestados na unidade ativa, execute `ies unidade sobrestados [--pagina N|--todas]`. O comando também aceita `listar-sobrestados`, `--pagina N` (1-based, padrão `1`) ou `--todas` (incompatível com `--pagina`). Para conferir a unidade antes da consulta, use `ies --unidade SIGLA unidade sobrestados`.

Com sessão válida, o comando segue em um GET o link de **Processos
Sobrestados** guardado para a instalação, sessão e unidade. Sem o link,
abre o Controle e lê a oferta atual, em dois GETs. Quando `--pagina N` (`N > 1`) é informada e o seletor ou seta da tela inicial oferece a página solicitada, a CLI envia um único POST no formulário `frmProcedimentoSobrestar` (`hdnInfraPaginaAtual = N - 1`). Com `--todas`, a CLI começa na página 1, percorre todas as páginas em ordem conferindo continuidade das faixas e unicidade de ID e NUP, e devolve a lista completa com `faixa_observada` de `1` até o total. A lista confirma a
unidade nos dois caminhos. Se a sessão vencer, a leitura segue a política
de relogin. Se a própria CLI renovar a sessão e a lista ainda não estiver
no índice, ela usa a tela do Controle carregada pelo login. Quando a lista
indexada for recusada e houver recuperação, a CLI consulta o Controle novamente.
[Sessão e relogin](sessao-login.md#relogin-único-nas-leituras)

Com `--json`, a resposta inclui `unidade`, `origem`, `requisicoes`, `total_declarado`, `total_observado` e `sobrestados`. Cada processo traz `id`, `numero`, `usuario`, `data_sobrestamento`, `motivo` e `vinculacao`. A data mantém a forma publicada pelo SEI. Uma vinculação identificada contém `id` e `numero`. Uma célula sem vínculo identificado resulta em `null`.

Quando a tela comprova lista vazia, os totais são zero e `sobrestados` é `[]`. A chave `faixa_observada` aparece para lista não vazia e informa o intervalo da página observada (`inicio` e `fim`). A CLI recusa página inexistente ou não oferecida (`PaginaNaoOferecida`), paginação inconsistente (`PaginacaoNaoSuportada`), unidade divergente, total incoerente e tela sem prova de lista ou zero. A falha sai com código 1 e sem resultado em `stdout`.

Os roteiros públicos das sete instalações registram listas em uma página ou vazias. [Evidência por instalação](../evidencias/unidade-listar_sobrestados.md).

No PEN3, a CLI retornou a mesma lista com dois GETs no índice vazio e um
com a oferta guardada. [Ensaio de reuso no PEN3](../../docs/validacao-live/2026-12-09-pen3-reuso-listas-unidade.md)
