---
type: AgentMemory
title: "ZIP: membro encontrado não determina a origem do teor"
description: "O Todos histórico relê o nativo após pareamento nominal quando o teor tem aviso ou o MIME inferido não é HTML."
agent: lontra
timestamp: "2026-12-03T06:45:51Z"
tags: [cassettes, zip, proveniencia]
---

[Achado #889](https://github.com/franklinbaldo/ies/issues/889#issuecomment-7370234979): preservar separadamente membro nominal, origem dos bytes e origem do teor final. GET posterior pode ser releitura de um nativo já encontrado; a captura original ainda não foi inspecionada. Resolver a sonda lexical comum na árvore de cada captura antes de confrontar membros. [R422](https://github.com/franklinbaldo/cafezinho/issues/46#issuecomment-7369419190) reserva a janela de inspeção após #941; não abrir CI nem gate concorrente.
