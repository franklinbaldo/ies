---
type: Contract
title: Processos da caixa por marcador
description: Consulta e paginação da visão R com restauração do filtro anterior
---

# `ies marcador listar-processos --id ID [--categoria recebidos|gerados] [--pagina N | --todas]` (#880)

Quando já existe uma trava de sessão, a operação precisa de acesso
exclusivo porque pode mudar a visão, a página ou o filtro do Controle.
Com a trava ocupada, a CLI devolve `ControleEmUsoPorOutroComando` antes
de qualquer pedido ao SEI. Aguarde o outro comando e repita a operação.
[Concorrência no Controle](../../docs/decisoes/sessao-login/leitura-coerente-da-sessao.md#concorrência-no-controle)

Use o comando em produção ou treinamento (`pen1`..`pen4`, `ufrj`, `go` e
bancada `sei.test`). A identidade vem do catálogo da visão por marcadores
da caixa. A consulta expõe totais, faixas e itens de recebidos e gerados
na visão R. Zero exige prova estrutural ou tabela com total zero.

Para pedir uma página, acrescente `--categoria recebidos|gerados --pagina N`,
com numeração a partir de um. A CLI usa o paginador da categoria na tela
filtrada, envia até um POST de paginação e confere a faixa publicada.
A saída JSON identifica a página e a categoria em `paginacao`.
Para ler todas as páginas, informe `--todas` (com ou sem `--categoria`):
a CLI percorre sequencialmente as categorias aplicáveis com o paginador
próprio de cada tabela antes de restaurar o filtro anterior da sessão. Validado
ao vivo em 2026-12-13 em `pen1`, `ufrj` e `go` (incluindo múltiplas páginas em Goiás).

Na bancada, a visão M tem catálogo e coorte próprios por origem, cenário e
unidade. A identidade decimal é lexical (501 e 0501 são distintos); cada
membro referencia a categoria e o ID opaco do processo na visão R.
Nome igual, ID de gestão igual ou associação processual igual não implicam
pertencimento à coorte. Escopo ausente não equivale a catálogo observado
vazio; a coorte não implica sincronização automática com a gestão.
A contagem sintética exige fonte R completa; não extrapola páginas ausentes.

Se a caixa já estiver filtrada pelo mesmo marcador, a consulta sem
página explícita usa a primeira página servida depois de conferir a identidade
do filtro no catálogo. Nesse caso, o filtro permanece como estava.

O filtro é estado de sessão. Nos demais casos, a consulta lê o valor anterior
e usa as ações publicadas para aplicar e restaurar o filtro. Ela confere
a unidade, o ID e o nome filtrado. A CLI deriva a restauração do formulário filtrado mais recente
aproveitável, mesmo quando a leitura da tabela falha, e confere novamente o
valor anterior em um GET da visão M. Uma página recebida e recusada pela
conferência também pode fornecer o formulário, sem publicar seus processos.
Se não for aproveitável, tenta o formulário filtrado anterior à paginação
e, por último, o da visão por marcadores anterior à aplicação.

Se a restauração ou sua releitura falhar, a CLI retorna erro, omite a lista
e orienta a conferência na interface. Nenhum POST tem repetição automática.
A verificação cobre o valor do filtro na sessão, não a posição anterior
da caixa. Se a leitura falhar depois de uma página filtrada confirmar a
troca e a restauração for comprovada, o erro conserva a causa da leitura e
informa que o filtro anterior foi restaurado. Sem prova da troca temporária,
a CLI não afirma que houve restauração. A paginação solicita uma categoria
por vez.

[Evidência histórica](../../contracts/evidencias/marcador-listar_processos.md)
e [replay](../../docs/validacao-replay/2026-11-04-unidade-listar-processos-acervo.md):
sete capturas, 3 GET e 2 POST por captura. A coleta de Goiás de 2026-12-06
registrou a segunda página de recebidos em R. A visão D segue pendente.
