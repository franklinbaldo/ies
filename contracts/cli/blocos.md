---
type: Contract
title: Comandos de blocos
description: Contratos da CLI para consultar e operar blocos de assinatura, internos e de reunião
---

# Comandos de blocos

Parte do [contrato da CLI](../cli.md).

- `ies bloco listar [--tipo assinatura|interno|reuniao]` e `ies bloco N`
  (leitura Web por menu observado; contratos
  [listar](bloco-listar.md) e [obter](bloco-obter.md); #256).
- `ies bloco criar [--tipo assinatura|interno|reuniao] --descricao TEXTO [--confirmar]`
  (criação de bloco de assinatura, interno ou de reunião com padrão `assinatura`; validado em treinamento nas 6 instalações alcançáveis e liberado em produção).
- `ies [--unidade ORIGEM] bloco alterar BLOCO --para DESTINO [--confirmar]`
  (prévia de acréscimo de destino; confirmação restrita à bancada sintética;
  na bancada, prévia e confirmação somente em Gerado,
  [proposta e limites](../../docs/proposta-bloco-destino-876.md), #876).
  A confirmação exige o 302 aceito e a releitura independente do cadastro
  completo de destinos e do detalhe do bloco. Uma falha de submissão
  preserva a causa tipada e encerra o fluxo sem GET posterior. Se as
  releituras após o 302 falharem, o erro conserva as causas de cadastro
  e detalhe. Cada POST ocorre uma vez.
- `ies [--unidade ORIGEM] bloco disponibilizar BLOCO [--confirmar]`
  (prévia e confirmação em produção e bancada; [contrato](bloco-disponibilizar.md), #876).
- `ies [--unidade GERADORA] bloco cancelar-disponibilizacao BLOCO [--confirmar]`
  (prévia e confirmação em produção e bancada; [contrato](bloco-cancelar-disponibilizacao.md), #876).
- `ies [--unidade RECEPTORA] bloco devolver BLOCO [--confirmar]`
  (prévia e confirmação em produção e bancada; [contrato](bloco-devolver.md), #876).
- `ies [--unidade GERADORA] bloco concluir BLOCO [--tipo assinatura|interno|reuniao] [--confirmar]`
  (prévia e confirmação em produção e bancada; [contrato](bloco-concluir.md), #876).
- `ies [--unidade GERADORA] bloco reabrir BLOCO [--tipo assinatura|interno|reuniao] [--confirmar]`
  (prévia e confirmação em produção e bancada com consulta ao filtro da sessão quando necessário; [contrato](bloco-reabrir.md), #876).
- `ies [--unidade GERADORA] bloco excluir BLOCO [--tipo assinatura|interno|reuniao] [--confirmar]`
  (bloco vazio de assinatura, interno ou reunião; prévia e confirmação em produção e bancada; [contrato](bloco-excluir.md), #876).
- `ies bloco anotar BLOCO --documento DOC --texto TEXTO [--confirmar]`
  (prévia e confirmação sintética para anotação em bloco de assinatura gerado. [Contrato](bloco-anotar.md)).
- `ies bloco retirar BLOCO --documento DOC [--confirmar]` ([retirada documental](bloco-retirar.md))
- `ies bloco incluir BLOCO --processo NUP | --documento DOC [--confirmar]`
  (contrato unificado de inclusão em bloco interno/reunião ou assinatura,
  [bloco.incluir](bloco-incluir.md), #381 e #343; confirmação documental e processual
  disponíveis em produção e bancada).
