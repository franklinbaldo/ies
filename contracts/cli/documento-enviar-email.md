---
type: CommandContract
title: Enviar documento por correio eletrônico
operation: documento.enviar_email
command: ies documento --processo NUP enviar-email NUMERO --de ENDERECO --para ENDERECO --assunto TEXTO --mensagem TEXTO [--confirmar]
effect: write
implementation: complete
---

# Enviar documento por correio eletrônico

Substitua os valores pelos dados do documento e por um remetente publicado no formulário
(`<option value="...">` mesmo quando o texto visível é ofuscado).

A prévia confere o processo e o documento na árvore, o remetente
publicado no formulário e os campos de destinatário, assunto e mensagem.
Com `--confirmar`, envia o documento selecionado uma vez e relê o
histórico do mesmo processo. Se o resultado ficar incerto, consulte o
histórico antes de decidir sobre um novo envio.

Se o SEI recusar o formulário explicitamente e o histórico permanecer
igual, a saída 1 traz `EnvioDeEmailRecusadoPeloSei` e a causa. Uma
mudança no histórico apesar da recusa mantém o resultado incerto.

Validado ao vivo em 2026-12-12: `pen1`, `pen2`, `pen4`, `ufrj` e `go`
(documento externo) **PASS** com releitura (`pen3`: prévia PASS e POST
bloqueado com HTTP 403 pelo WAF Cloudflare sem efeito colateral; `unb`
`NOT_RUN`); uso em produção liberado.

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

Use `--json` para obter o número e os IDs conferidos, o estado, a
correspondência quando confirmada e a contagem de requisições. A bancada
grava somente o andamento sintético no SQLite e aceita destinatário
em `example.test`.
