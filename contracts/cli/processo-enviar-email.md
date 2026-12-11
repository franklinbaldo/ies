---
type: CommandContract
title: Enviar processo por correio eletrônico
operation: processo.enviar_email
command: ies processo enviar-email NUP --de ENDERECO --para ENDERECO --assunto TEXTO --mensagem TEXTO [--confirmar]
effect: write
implementation: partial
---

# Enviar processo por correio eletrônico

O envio do processo usa a oferta da barra do nó raiz e o formulário
`frmEmail`. O formulário do primeiro cenário publica remetentes da
unidade e uma lista de anexos vazia. A prévia confere o remetente e a
identidade do processo. Em treinamento, `--confirmar` envia um POST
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

O gravador omite o corpo do POST. O andamento confirma o registro de
envio no SEI. A entrega depende da caixa postal do destinatário.
