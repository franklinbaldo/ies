---
type: SEIObservation
title: Salvamento no CKEditor e exportação PDF integral em Goiás
description: Sessão manual de treinamento com releitura de documento e conferência do PDF nativo
---

# CKEditor e PDF integral em Goiás

Em 6 de dezembro de 2026, uma sessão manual no SEI de treinamento de Goiás
5.0.3, na unidade CGE/GETEC-18153, usou o processo descartável
`202611867000128`. O processo já continha os despachos `8447782` e
`8447744`. Nenhum comando do IES realizou a gravação ou a exportação.

## Salvar e reler no CKEditor 5

O despacho `8447744` estava na versão 3, sem indicação de assinatura na
visualização. A edição acrescentou um marcador sintético à seção principal.
O HTML das outras seções permaneceu igual na comparação local antes da
confirmação. Na releitura independente pela árvore, o mesmo documento
apareceu na versão 4 com o marcador persistido e sem indicação de assinatura.

**Resultado observado:** salvamento e releitura confirmados. **Corpo do POST
original:** NOT_RUN. O Chrome abriu o editor em uma janela separada, cuja
trilha de rede coletada não registrou o envio. A releitura não prova
paridade do payload, nem preservação remota de todas as seções.

O [ensaio seguinte do editor](2026-12-06-go-cassette-editor.md) capturou
o POST da versão 4 e confirmou a versão 5.

## Gerar PDF integral

| Etapa | Evidência |
| --- | --- |
| Formulário | GET `procedimento_gerar_pdf`, HTTP 200, `frmProcedimentoPdf`, modo integral `T` selecionado |
| Geração | Um POST `procedimento_gerar_pdf`, HTTP 200, com `hdnInfraTipoPagina=2`, `rdoTipo=T`, `hdnDocumentosExceto=`, `hdnDocumentosApenas=` e `hdnFlagGerar=1` |
| Oferta de download | A resposta atribuiu ao `ifrDownload.src` o link publicado de `exibir_arquivo` com a mesma identidade interna do processo |
| Arquivo | GET `exibir_arquivo`, HTTP 200, `application/pdf`, 60.552 bytes |
| Conteúdo local | A extração de texto encontrou o NUP, os dois números de despacho e o marcador recém-persistido |

SHA-256 do PDF original:
`e7ffd56370cb4eecb06e7941925553c17423fcf6e28e8d95e8a274bf5dd9480c`.
O binário ficou fora do Git. O teste de formulário usa valores observados
e uma URL sintética. Essa observação comprova a exportação integral do
processo de teste em Goiás. O SEI de treinamento da UnB não respondeu
às tentativas de conexão nesta rodada.

## Prova offline com o PDF original

No commit `bcf4096a`, o [teste com bytes originais](../../tests/aies_pdf_externo_cli/exportacao/go.rs)
passou no Jatobá (1 teste, 0 falhas). A CLI real leu a árvore reconstruída,
enviou os cinco campos observados, seguiu o iframe e comparou o arquivo
baixado byte a byte com o PDF de Goiás, incluindo tamanho e SHA-256.
O anti-IES serviu o binário original a partir de SQLite na bancada local.

A [compilação Linux](https://github.com/franklinbaldo/ies/actions/runs/47669253022)
empacotou apenas os executáveis. O PDF foi transferido pelo túnel privado
para o teste e a remoção do diretório temporário no Jatobá foi verificada.
O HTML do circuito é uma projeção do fluxo observado. Um ensaio da CLI
conectada ao SEI de treinamento ainda está pendente.

O mesmo teste passou com o código de `bd714b63`, que inclui a
proteção contra revisões divergentes e a espera de leitura da
exportação. A CLI baixou os mesmos 60.552 bytes no anti-IES e conferiu
o SHA-256 original. A [compilação da revalidação](https://github.com/franklinbaldo/ies/actions/runs/47690726191)
empacotou os executáveis. O teste rodou no Jatobá e a cópia temporária
do PDF foi removida ao final.
