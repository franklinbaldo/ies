---
type: CommandContract
title: Movimentar documento entre processos com releitura bilateral
operation: documento.mover
command: ies documento mover DOC --para NUP --motivo TEXTO [--confirmar]
effect: write-document-movement
implementation: partial
---
# documento mover

`ies documento mover DOC --para NUP --motivo TEXTO [--confirmar]`

A prévia abre o documento e a oferta assinada na sua barra, lê o formulário
`frmDocumentoMover` e consulta o destino por `protocolo_RI1023`. Não envia
POST mutador. Exige número e ID do destino distintos da origem, identidade
do documento e motivo não vazio. `--confirmar` é limitado a origens de
treinamento/bancada. Envia uma única vez e confere de novo as árvores de
ambos os processos. Na origem, o documento deve sair da lista normal e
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
O corpo do POST original não foi capturado; os controles seguem o oráculo
Todos `src/todos/movimentacao.py` e a tela observada. Não se presume
disponibilidade da operação em todo perfil/instalação. No SEI 5.0 de GO,
a operação é observada em documento externo, não em documento nativo
([manual do SEI](https://manuais.processoeletronico.gov.br/pt-br/latest/SEI/Outras_operacoes_com_documentos.html#mover-documentos-externos)
e Todos). A CLI continua derivando a disponibilidade da oferta do servidor.
Na bancada, a primeira fatia de PDF externo exige tipo compatível no
destino; essa restrição do modelo sintético não é uma regra universal do SEI. Replay da CLI e
ensaio de treinamento NOT_RUN nesta proposta; anti-IES e E2E na mesma PR.
