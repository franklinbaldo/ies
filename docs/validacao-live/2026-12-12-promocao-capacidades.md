---
type: SEIObservation
title: Validação ao vivo e promoção de capacidades nas instalações de treinamento (12/12/2026)
description: Ensaios ao vivo em instalações de treinamento para promover escritas verificadas ao uso em produção
---

# Validação ao vivo — promoção de capacidades (12/12/2026)

Registro contínuo dos ensaios ao vivo realizados nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), seguindo: prévia explícita, no máximo um envio mutador com `--confirmar` (sem retry automático) e releitura independente antes da promoção em [src/origem_de_treinamento.rs](../../src/origem_de_treinamento.rs).

## Escopo inicial

- Operações de catálogos de unidade (`grupo-acompanhamento`, `grupo-email`, `texto-padrao`: `criar`, `alterar`, `excluir`).
- Operações de processo e documento (`processo ponto-de-controle`, `processo duplicar`, `processo excluir`, `documento alterar`, `documento comentar`, `documento excluir`, `documento mover`, `documento incluir`, `documento criar-relacionada`, `documento enviar-email`, `processo enviar-email`, `processo liberar-acesso-externo`, `processo cancelar-acesso-externo`, `documento liberar-assinatura-externa`, `documento cancelar-assinatura-externa`, `documento agendar-publicacao`, `documento cancelar-publicacao`).
- Capacidades restritas à bancada que já usam fluxos/cassettes reais (`bloco anotar`, `bloco retirar`, `bloco alterar`, `grupo-bloco`, `grupo-contato`).
