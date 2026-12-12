---
type: CommandContract
title: Devolver bloco de assinatura
description: Prévia e confirmação de devolução de bloco recebido
operation: bloco.devolver
command: ies bloco devolver BLOCO [--confirmar]
effect: write
implementation: full
---

# ies bloco devolver BLOCO [--confirmar]

Disponível para produção após validação nas instalações de treinamento com múltiplas unidades (`UFRJ` e `GO`; `PEN1`–`PEN4` monounidade e `UnB` `NOT_RUN`) e na bancada sintética. A identidade é lexical.
A CLI consulta a lista de assinatura e exige estado **Recebido**, link de
detalhe concordante e oferta única de devolução na mesma linha. A CLI
interpreta a oferta publicada na linha como texto.

Sem --confirmar, apenas prévia, sem POST. Com --confirmar, exige
detalhe integral, deriva a submissão (`bloco_retornar` via `frmBlocoLista` no SEI real,
admitindo listas paginadas acima de 50 registros, ou formulário sintético na bancada)
e faz um único POST. Após o POST, a CLI confere o cabeçalho `Location` e usa o link publicado no
menu para reler a lista na mesma unidade. A releitura confere a retirada
do bloco alvo, redução do total declarado e preservação das outras linhas visíveis. O recibo confirma a retirada
na receptora. O teste multiunidade confere também o SQLite da geradora e dos
demais receptores.

Quando a CLI valida o link da lista no índice da sessão e unidade, a prévia
usa uma requisição e a confirmação usa cinco, incluindo o POST e a releitura.
Sem índice, a prévia usa duas requisições e a confirmação usa sete.

JSON candidato: unidade, bloco lido antes da operação, alterado
(false na prévia, true somente após confirmação). Saída 1 sem recibo
em caso de erro, incluindo efeito incerto após POST; consultar antes
de repetir.

Referências: [card UnB](../../cassettes/unb/bloco-devolver-unb--f91bc4cdddf0.md),
[card UFRJ](../../cassettes/ufrj/bloco-devolver-ufrj--5ec0a808f72d.md) e
HTML versionado do Todos `tests/paginas_reais/menu_blocos.html`.
O replay da UFRJ lê a oferta de devolução e as listas das duas unidades
na captura original. Depois do POST, a receptora deixa de listar o bloco
e a geradora mostra o mesmo identificador como Retornado. A captura
preserva a resposta 302 e omite o corpo da requisição. A submissão e o
formulário do anti-IES pertencem à bancada sintética.
[Teste de replay da UFRJ](../../src/bloco/acervo/devolucao.rs)
