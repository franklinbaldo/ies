---
type: CommandContract
title: Enviar processo por correio eletrônico
operation: processo.enviar_email
command: ies processo enviar-email NUP --de ENDERECO --para ENDERECO --assunto TEXTO --mensagem TEXTO [--confirmar]
effect: write
implementation: complete
---

# Enviar processo por correio eletrônico

O envio do processo usa a oferta da barra do nó raiz e o formulário
`frmEmail`. O formulário do primeiro cenário publica remetentes da
unidade (`<option value="...">` mesmo quando o texto visível é ofuscado) e
uma lista de anexos vazia. A prévia confere o remetente e a
identidade do processo. A confirmação (`--confirmar`) envia um POST
e exige um novo registro no histórico do mesmo processo.

Se o SEI recusar o formulário explicitamente e o histórico permanecer
igual, a saída 1 traz `EnvioDeEmailRecusadoPeloSei` e a causa. Uma
mudança no histórico apesar da recusa mantém o resultado incerto.

O [PEN1](../../cassettes/pen1/processo-enviar-email-pen1--e496d96004b2.md)
registra a barra, a janela e o formulário nos passos 10–12. O POST do
passo 15 mostra o aceite. Os históricos 14 e 17 registram o novo
andamento. [Goiás](../../cassettes/go/processo-enviar-email-go--b24c1ffccbde.md)
publica o link por variável na janela e registra formulário, aceite e
releitura nos passos 11–18.

Validado ao vivo em 2026-12-12: prévias em `pen1..pen4`, `ufrj`, `go`;
confirmação e releitura aprovadas em `ufrj` e `go` (`pen1..pen4` retornam
403 do WAF de borda antes do SEI; `unb` `NOT_RUN`); uso em produção liberado.
A entrega depende da caixa postal do destinatário.
