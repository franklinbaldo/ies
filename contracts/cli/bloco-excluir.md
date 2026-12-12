---
type: CommandContract
title: Excluir bloco de assinatura vazio
description: Prévia e exclusão singular confirmada com releitura integral
operation: bloco.excluir
command: ies bloco excluir BLOCO [--confirmar]
effect: write
implementation: full
---

# ies bloco excluir BLOCO [--confirmar]

Disponível para produção após validação nas 6 instalações de treinamento
alcançáveis (`PEN1`–`PEN4`, `UFRJ`, `GO`; `UnB` `NOT_RUN`) e na bancada sintética. Identidade lexical, estado
Gerado, oferta singular na linha (`bloco_excluir` em `frmBlocoLista` no SEI real) e detalhe vazio observado. Sem confirmar,
somente leituras. Com confirmação, um POST singular, sem seguir Location
nem repetir a escrita. Relê a lista na mesma unidade, consulta
o filtro de todos os estados, inclusive Concluído, e restaura o filtro padrão no SEI real. Apenas ausência em
escopo integral confirma a exclusão; página parcial ou filtro ocultando
estados não serve. A consulta de filtro é um POST não mutador de bloco.
JSON: unidade, bloco (fotografia anterior), excluido. Falha não implica
ausência de efeito. Cadastro e destinos do alvo são retirados; identidade
não reutilizada. Não exclui bloco com documentos ou vínculos receptores.

A CLI reutiliza a oferta da lista quando a resposta confirma o escopo da
sessão e da unidade. Se precisar reencontrar a oferta, consulta o Controle.
Com a oferta no índice, a prévia faz duas requisições e a confirmação faz
cinco. Sem índice, esses caminhos fazem três e sete requisições.

Hipótese sintética, não replay da ação PEN3. #876.
