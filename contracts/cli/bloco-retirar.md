---
type: CommandContract
title: Retirar documento ou processo de um bloco
operation: bloco.retirar
command: ies bloco retirar BLOCO [--tipo assinatura|interno|reuniao] (--documento DOC | --processo NUP) [--confirmar]
effect: write
implementation: implemented
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
---

# Retirar um documento ou processo do bloco

Para conferir a retirada de um item, execute `ies bloco retirar BLOCO --documento DOC` (blocos de assinatura, padrão) ou `ies bloco retirar BLOCO --tipo interno|reuniao --processo NUP` (blocos internos ou de reunião). A prévia consulta a unidade atual, localiza o bloco **Gerado** do tipo selecionado e confere a identidade publicada na linha (`acaoExcluir(..., 'G')` para documentos e `acaoExcluir(..., 'P')` para processos). `BLOCO`, `DOC` e `NUP` preservam zeros à esquerda.

Para retirar a associação, acrescente `--confirmar`. O documento ou processo continua no SEI. O comando envia um POST e confere o retorno ao mesmo bloco. Em seguida, consulta novamente a lista e o detalhe para verificar que a associação sumiu e os demais itens foram preservados. A CLI usa o link da lista quando ele confere com a sessão e a unidade. Se precisar reencontrar o link, consulta o Controle. Quando a retirada remove o último item, a confirmação exige uma resposta de detalhe vazia.

Com `--json`, o comando retorna `unidade`, `tipo`, `bloco`, `documento` (ou `processo` quando aplicável), `total_anterior`, `confirmado`, `retirado` e `requisicoes`. Sem índice, a prévia faz três GETs e a confirmação faz seis GETs e um POST. Com o link da lista já disponível no índice, a prévia faz dois GETs e a confirmação faz quatro GETs e um POST. Se houver falha após o envio, consulte o detalhe antes de repetir.

O replay da UnB confere a ação da linha, o 302 e a lista relida. O corpo da requisição POST está ausente na gravação e a bancada deriva a submissão do formulário observado. [Evidência original de retirada](../evidencias/bloco-retirar.md).
