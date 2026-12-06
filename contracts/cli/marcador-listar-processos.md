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

O filtro é estado de sessão, portanto a consulta pode enviar POST. Captura
valor anterior, usa as ações publicadas para aplicar e restaurar, verifica
unidade, ID e nome filtrado e tenta restaurar mesmo após erro na leitura.
Não repete POST automaticamente. Falha de restauração deve impedir sucesso
e orientar conferência na interface. Restauração do valor não certifica
restauração de toda a visualização ou snapshot transacional.

[Evidência histórica](../../contracts/evidencias/marcador-listar_processos.md)
e [replay](../../docs/validacao-replay/2026-11-04-unidade-listar-processos-acervo.md):
sete capturas, 3 GET e 2 POST por captura; D e página 2 não comprovadas.
O candidato sintético não certifica compatibilidade live. Sem exclusão ou
alteração cadastral; nenhum gate novo.
