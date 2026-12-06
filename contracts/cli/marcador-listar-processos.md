---
type: Contract
title: Processos da caixa por marcador
description: Consulta focal da visão R com restauração do filtro anterior
---

# `ies marcador listar-processos --id ID` (#880)

Candidato experimental restrito à bancada sei.test. A identidade vem da visão
por marcadores da caixa, não do cadastro de gestão nem de uma junção lexical
com as associações de processo. Consulta a primeira página R e expõe os totais,
faixas e itens de recebidos e gerados; cobertura parcial não é lista completa.
Zero exige prova estrutural ou tabela com total zero.

Na bancada, a visão M tem catálogo e coorte próprios por origem, cenário e
unidade. A identidade decimal é lexical (501 e 0501 são distintos); cada
membro referencia a categoria e o ID opaco do processo na visão R.
Nome igual, ID de gestão igual ou associação processual igual não implicam
pertencimento à coorte. Escopo ausente não equivale a catálogo observado
vazio; a coorte não implica sincronização automática com a gestão.
A contagem sintética exige fonte R completa; não extrapola páginas ausentes.

O filtro é estado de sessão. A consulta lê o valor anterior, usa as ações
publicadas para aplicar e restaurar o filtro e confere a unidade, o ID e o
nome filtrado. A CLI envia o POST de restauração mesmo quando a leitura
filtrada falha. Depois da resposta do POST, faz um GET da visão M para
conferir a unidade e o valor anterior.

Se a restauração ou sua releitura falhar, a CLI retorna erro, omite a lista
e orienta a conferência na interface. Nenhum POST tem repetição automática.
A verificação cobre o valor do filtro na sessão.

[Evidência histórica](../../contracts/evidencias/marcador-listar_processos.md)
e [replay](../../docs/validacao-replay/2026-11-04-unidade-listar-processos-acervo.md):
sete capturas, 3 GET e 2 POST por captura; D e página 2 não comprovadas.
O candidato sintético não certifica compatibilidade live. Sem exclusão ou
alteração cadastral; nenhum gate novo.
