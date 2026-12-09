---
type: CommandContract
title: Retirar um documento do bloco de assinatura
operation: bloco.retirar
command: ies bloco retirar
effect: write
implementation: partial
source_commit: 3d4a38c3b5987e4a8fc7f97ded188c4876ed77cd
---

# Retirar um documento do bloco de assinatura

Para conferir a retirada de um documento, execute `ies bloco retirar BLOCO
--documento DOC`. A prévia consulta a unidade atual, localiza o bloco de
assinatura **Gerado** e confere a identidade publicada na linha do documento.
`BLOCO` e `DOC` preservam zeros à esquerda.

Para retirar a associação na bancada sintética, acrescente `--confirmar`. O
documento continua no processo. O comando envia um POST e confere o retorno
ao mesmo bloco. Em seguida, consulta novamente a lista e o detalhe para verificar
que a associação sumiu e os demais itens foram preservados. A CLI usa o link da
lista quando ele confere com a sessão e a unidade. Se precisar reencontrar o
link, consulta o Controle. Quando a retirada
remove o último item, a confirmação exige uma resposta de detalhe vazia.

Com `--json`, o comando retorna `unidade`, `bloco`, `documento`,
`total_anterior`, `confirmado`, `retirado` e `requisicoes`. Sem índice, a
prévia faz três GETs e a confirmação faz seis GETs e um POST. Com o link da lista
já disponível no índice, a prévia faz dois GETs e a confirmação faz quatro GETs
e um POST. Se houver falha após o envio,
consulte o detalhe antes de repetir.

O replay da UnB confere a ação da linha, o 302 e a lista relida. O corpo da
requisição POST está ausente na gravação e a bancada deriva a submissão do
formulário observado. [Evidência original de retirada](../evidencias/bloco-retirar.md).
