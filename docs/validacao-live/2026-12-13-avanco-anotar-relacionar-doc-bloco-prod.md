---
type: SEIObservation
title: Avanço e validação ao vivo de processo anotar/relacionar, documento alterar e bloco listar para produção (13/12/2026)
description: Frente de investigação, implementação em IES/anti-IES/iesei e validação ao vivo nas instalações públicas de treinamento alcançáveis para liberar novas capacidades em produção
---

# Avanço de capacidades do IES — treinamento para produção (13/12/2026)

Frente iniciada sobre `origin/main` (`ab0348e`) para investigar, implementar e validar ao vivo capacidades da CLI do IES nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), com prévia explícita antes de cada escrita, confirmação única (`--confirmar`, sem retry automático), releitura independente e limpeza dos dados descartáveis antes da liberação em produção.

## Conectividade inicial das instalações

- `pen1` (`https://sei.orgao1.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 302`).
- `pen2` (`https://sei.orgao2.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 302`).
- `pen3` (`https://sei.orgao3.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 302`).
- `pen4` (`https://sei.orgao4.tramita.processoeletronico.gov.br/sei`): acessível (`HTTP 302`).
- `ufrj` (`https://teste.sei.tic.ufrj.br/sei`): acessível (`HTTP 302`).
- `go` (`https://seitreinamento.go.gov.br/sei`): acessível (`HTTP 302`).
- `unb` (`https://sei.treinamento.unb.br/sei`): `NOT_RUN` (timeout de conexão HTTPS nesta rede).

## Frentes planejadas

1. **`ies processo anotar` (`--prioridade`, `--sem-prioridade` e leitura de `prioridade`)**:
   - Investigar nas instalações reais (`pen1..pen4`, `ufrj`, `go`) a marcação `chkSinPrioridade` em `frmAnotacaoCadastro` e atualizar consulta, prévia, confirmação, releitura, `anti-ies` e contratos.
2. **`ies processo relacionar NUP` (listagem sem `--com`)**:
   - Permitir consultar a lista de processos relacionados (`frmProcedimentoListarRelacionamentos` / `tblProtocolosRelacionados`) sem mutação quando `--com` não for informado.
3. **`ies documento alterar` (campos cadastrais adicionais, como `--numero` e `--data`)**:
   - Verificar nos formulários reais de SEI 4.0/4.1/5.0 os campos editáveis `txtNumero` e `txtDataElaboracao` (além de interessados/destinatários conforme oferta real), ampliar a CLI, `anti-ies` e releitura independente.
4. **`ies bloco listar` (filtros `--estado`, `--grupo`, `--palavras`)**:
   - Investigar os controles de filtro de `frmBlocoLista` (`chkSinEstado*`, `selGrupoBloco`, `txtPalavrasPesquisaBloco`), ampliar `ies bloco listar` com compatibilidade total com `--pagina` e `--todas`, e validar ao vivo.

## Regras de segurança

- Sessões e arquivos privados (`0700`/`0600`) apenas fora do repositório.
- Nenhuma credencial, cookie, `infra_hash` ou URL assinada será gravada em commits ou documentos.
