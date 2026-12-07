---
type: CommandContract
title: Enviar documento por correio eletrônico
operation: documento.enviar_email
command: ies documento enviar-email NUMERO --processo NUP --de ENDERECO --para ENDERECO --assunto TEXTO --mensagem TEXTO [--confirmar]
effect: write
implementation: stub
---

# Enviar documento por correio eletrônico

Sintaxe proposta para o primeiro cenário. O replay verifica a oferta, o
formulário, o aceite do SEI e o novo andamento no histórico.

A prévia deve conferir o processo e o documento na árvore, o remetente
publicado no formulário e os campos de destinatário, assunto e mensagem.
A confirmação deve enviar o documento selecionado uma vez e reler o
histórico do mesmo processo. Se o resultado ficar incerto, consulte o
histórico antes de decidir sobre um novo envio.

No [PEN1](../../cassettes/pen1/documento-enviar-email-pen1--9d67c3f5a210.md),
a barra e a janela de trabalho publicam a oferta nos passos 31 e 32.
O formulário aparece no passo 33. O histórico do passo 35 antecede
a confirmação. O passo 36 retorna HTTP 200 com a mensagem de envio e
o histórico do passo 38 acrescenta o registro de correspondência
eletrônica. O POST do passo 21 também retorna HTTP 200 e exibe um alerta
de erro.

A captura conserva a resposta e omite o corpo do POST. O andamento
registra o aceite no histórico do SEI. A entrega ao destinatário
depende da caixa postal, conforme o aviso da própria aplicação.
