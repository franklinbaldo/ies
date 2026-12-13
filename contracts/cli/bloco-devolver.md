---
type: CommandContract
title: Devolver bloco de assinatura ou reunião
description: Prévia e confirmação de devolução de bloco recebido
operation: bloco.devolver
command: ies bloco devolver BLOCO [--tipo assinatura|reuniao] [--confirmar]
effect: write
implementation: implemented
---

# ies bloco devolver BLOCO [--tipo assinatura|reuniao] [--confirmar]

Suportado no SEI real (ação inline `acaoRetornarBloco` para `bloco_retornar` diretamente em `frmBlocoLista`, validado ao vivo em instalações multiunidade UFRJ e GO) e na bancada sintética `https://sei.test/sei`. Identidade lexical. A CLI consulta a lista do tipo selecionado (`assinatura` por padrão, ou `reuniao`; `interno` é recusado) e exige estado **Recebido**, link de detalhe concordante e oferta única de devolução na mesma linha (`onclick="acaoRetornarBloco('ID');"`).

Sem --confirmar, apenas prévia, sem POST. Com --confirmar, exige detalhe observado, deriva a submissão (inline no SEI real, ou formulário sintético na bancada) e faz um único POST. Após o POST, a CLI confere o cabeçalho `Location` e usa o link publicado no menu para reler a lista na mesma unidade, confirmando a retirada do bloco alvo e preservando os demais blocos.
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
