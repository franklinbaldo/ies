---
type: CommandContract
title: Disponibilizar bloco de assinatura
description: Prévia e confirmação da disponibilização de bloco de assinatura com releitura semântica
operation: bloco.disponibilizar
command: ies bloco disponibilizar BLOCO [--confirmar]
effect: write
implementation: partial
---

# ies bloco disponibilizar

Opera no SEI real (validado em treinamento e liberado em produção) e na
bancada sintética.

A lista de assinatura permite selecionar exatamente uma identidade
numérica, conservando a grafia lexical do identificador publicado. A linha
deve estar Gerado, com destinos cadastrados (cadastro `bloco_assinatura_alterar`
presente), documentos no detalhe e ação única oferecida (`bloco_disponibilizar`
via `acaoDisponibilizar` ou formulário sintético).

Sem --confirmar, apenas ler e derivar a submissão. Com confirmação, enviar uma
única submissão, exigir aceite 302 e reler Controle, lista e detalhe (no SEI
real a linha Disponibilizado omite o link `bloco_assinatura_alterar`). Não
navegar pelo Location, não repetir POST. Só publicar sucesso quando o estado
muda de Gerado para Disponibilizado, preservando membros e identidade, e a
ação `disponibilizar` desaparece.

Na bancada multiunidade, rotas configuradas materializam vínculos nas
receptoras na mesma transação. O recibo confirma a releitura Web da geradora.

JSON: bloco (identidade lexical), unidade, antes ("Gerado"), pretendido
("Disponibilizado"), disponibilizado (booleano). Prévia: false; confirmação
comprovada: true. Erro: saída 1 e sem recibo de sucesso, preservando aviso de
efeito incerto após tentativa de envio. Validado ao vivo nas instalações de
treinamento (`docs/validacao-live/2026-12-12-avanco-blocos-documentos.md`).
