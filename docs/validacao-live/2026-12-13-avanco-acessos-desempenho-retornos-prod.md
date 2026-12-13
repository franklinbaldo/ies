---
type: SEIObservation
title: Avanço e validação ao vivo de acessos, desempenho, retornos e capacidades do IES em treinamento para produção (13/12/2026)
description: Plano e registro vivo da investigação, implementação em IES/anti-IES e validação ao vivo nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb NOT_RUN se inacessível) para liberar capacidades ampliadas para produção
---

# Avanço de capacidades do IES — treinamento para produção (13/12/2026)

Ensaios conduzidos nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões privadas `0700` e arquivos `0600` fora do repositório, prévia explícita antes de qualquer escrita, confirmação única (`--confirmar`, sem retry automático) e releitura independente do efeito antes de liberar uso em produção. Nenhum cookie, senha, `infra_hash` ou URL assinada será registrado.

## Frentes planejadas

1. **`ies usuario listar-acessos [--pagina N | --todas]`**:
   - Remover a limitação de página única (`Consulta de acessos exige uma tabela em uma página`), oferecendo paginação Infra completa (`--pagina N`, `--todas` com restauração de página e unicidade), suporte no `anti-ies` e validação ao vivo nas instalações alcançáveis.
2. **`ies unidade desempenho`**:
   - Investigar ao vivo em `pen1..pen4`, `ufrj` e `go` os filtros de órgão (`selOrgao`), tipo de processo (`txtTipoProcedimento` / `hdnIdTipoProcedimento` / `hdnTiposProcedimento`) e paginação de `frmEstatisticasDesempenho`, implementando no IES e no `anti-ies` com validação ao vivo.
3. **`ies unidade retornos`**:
   - Investigar ao vivo e no acervo a paginação de `retorno_programado_listar` (`Aguardando` / `Devolver`), eliminando a recusa `ListaDeRetornosComMaisDeUmaPagina` quando houver suporte à paginação.
4. **Validação ao vivo e produção**:
   - Ensaiar cada capacidade em `pen1..pen4`, `ufrj` e `go` (`unb` `NOT_RUN` se inacessível nesta rede) e garantir liberação para uso em produção.
