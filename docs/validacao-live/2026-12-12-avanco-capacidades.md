---
type: SEIObservation
title: Avanço e promoção de capacidades do IES em instalações de treinamento (12/12/2026)
description: Plano vivo de validação nas instalações públicas de treinamento (pen1, pen2, pen3, pen4, ufrj, go, unb) para correção de divergências do SEI real e promoção para produção
---

# Avanço e promoção de capacidades do IES (12/12/2026)

PR iniciada para validar comandos ainda restritos às instalações de treinamento (ou à bancada sintética) contra as instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), corrigir eventuais divergências observadas no SEI real com regressões e promover as capacidades comprovadas para uso em produção.

## Escopo inicial de validação

1. `ies grupo-bloco criar|alterar|excluir`
2. `ies grupo-contato criar|alterar|excluir`
3. `ies documento enviar-email`
4. `ies documento criar-relacionada`
5. `ies documento agendar-publicacao|cancelar-publicacao`
6. `ies documento liberar-assinatura-externa|cancelar-assinatura-externa`
7. `ies documento criar --texto-padrao|--modelo` e `ies processo alterar` (quando aplicável nas instalações de treinamento)

## Registro de execuções

_Em andamento: aguardando compilação local e primeiros ensaios nas instalações de treinamento._
