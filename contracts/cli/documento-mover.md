---
type: CommandContract
title: Movimentar documento entre processos com releitura bilateral
operation: documento.mover
command: ies documento mover DOC --para NUP --motivo TEXTO [--confirmar]
effect: write-document-movement
implementation: complete
---
# documento mover

`ies documento mover DOC --para NUP --motivo TEXTO [--confirmar]`

A prévia abre o documento e a oferta assinada na sua barra, lê o formulário
`frmDocumentoMover` e consulta o destino por `protocolo_RI1023`. Não envia
POST mutador. Exige número e ID do destino distintos da origem, identidade
do documento e motivo não vazio. `--confirmar` envia uma única vez e
confere de novo as árvores de ambos os processos. Na origem, o documento
deve sair da lista normal e
o nó movido deve indicar o destino; no destino, deve aparecer o mesmo ID
e número SEI. Listas incompletas não comprovam efeito. Resposta perdida
não autoriza repetir a escrita.

Uma recusa explícita do formulário pelo SEI (`ValidacaoRecusadaPeloSei`)
prevalece mesmo se as releituras mostrarem o documento movido. A CLI sai
com erro e preserva as duas observações para conferência; não publica
confirmação. Falha de transporte, inclusive status HTTP, continua ambígua:
somente as duas provas independentes e coerentes podem confirmar o efeito.
Se uma releitura falhar, o erro conserva a outra árvore observada e a causa
da falha. A recusa ou falha nunca dispara novo POST.

JSON: numero, id_documento, processo_origem, id_origem, processo_destino,
id_destino, motivo, confirmado, alterado, requisicoes,
resposta_post_reconhecida (null na prévia). Nenhuma URL assinada.

Evidência: [GO](../../cassettes/go/documento-mover-cancelar-go--a152c0306b45.md),
passos 37–42; [replay observacional #1068](https://github.com/franklinbaldo/ies/pull/1068).
Validado ao vivo em 2026-12-12 em `pen1`, `pen2`, `pen3` e `go` (4/4 onde a
movimentação foi oferecida; `pen4` e `ufrj` retornaram recusa fechada
`MovimentacaoNaoOferecidaOuAmbigua`; `unb` `NOT_RUN`); uso em produção liberado.
