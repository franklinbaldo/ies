---
type: CommandContract
title: Enviar processo por correio eletrônico
operation: processo.enviar_email
command: ies processo enviar-email NUP --de ENDERECO --para ENDERECO [--para ENDERECO ...] [--cco] [--documento NUMERO ...] --assunto TEXTO --mensagem TEXTO [--confirmar]
effect: write
implementation: complete
---

# Enviar processo por correio eletrônico

O envio do processo usa a oferta da barra do nó raiz e o formulário
`frmEmail`. O formulário publica remetentes da unidade (`<option value="...">`
mesmo quando o texto visível é ofuscado). Repita `--para` para informar
múltiplos destinatários (enviados em `hdnDestinatario` separados por `;`),
use `--cco` para marcar `chkSinCCO` e repita `--documento NUMERO` para
selecionar anexos pela lupa `documento_selecionar` (coluna `Nº SEI`,
preenchendo `hdnDocumentos`). Destinatários duplicados ou documentos não
oferecidos pela lupa são recusados antes de qualquer POST mutador.

A prévia confere o remetente, os destinatários, os anexos quando
solicitados e a identidade do processo. A confirmação (`--confirmar`) envia
um POST e exige um novo registro no histórico do mesmo processo. Em `--json`,
o recibo inclui `para`, `cco` e `documentos`.

Se o SEI recusar o formulário explicitamente e o histórico permanecer
igual, a saída 1 traz `EnvioDeEmailRecusadoPeloSei` e a causa. Uma
 mudança no histórico apesar da recusa mantém o resultado incerto.

O [PEN1](../../cassettes/pen1/processo-enviar-email-pen1--e496d96004b2.md)
registra a barra, a janela e o formulário nos passos 10–12. O POST do
passo 15 mostra o aceite. Os históricos 14 e 17 registram o novo
andamento. [Goiás](../../cassettes/go/processo-enviar-email-go--b24c1ffccbde.md)
publica o link por variável na janela e registra formulário, aceite e
releitura nos passos 11–18.

Validado ao vivo em 2026-12-13 com múltiplos `--para` e `--cco`: confirmação
e releitura **PASS** em `pen1`, `pen2`, `pen4`, `ufrj` (todos com `--documento`
anexo) e `go` (sem anexo); `pen3` prévia **PASS** com `--documento` (POST
falha com `EnvioDeEmailIncerto` por SMTP indisponível na instalação; `unb`
`NOT_RUN`); uso em produção liberado.
A entrega depende da caixa postal do destinatário.
