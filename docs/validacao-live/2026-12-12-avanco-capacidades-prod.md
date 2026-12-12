---
type: SEIObservation
title: Avanço e validação ao vivo de capacidades do IES em treinamento para produção (12/12/2026 — rodada 2)
description: Registro vivo de investigação, correções, ensaios nas instalações públicas de treinamento e liberação para produção
---

# Avanço de capacidades do IES — treinamento para produção (12/12/2026)

Ensaios nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões privadas `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, no máximo um envio mutador com `--confirmar` (sem retry automático) e releitura independente antes da liberação para produção em [src/origem_de_treinamento.rs](../../src/origem_de_treinamento.rs).

## Frente de trabalho

1. **`ies documento criar-relacionada`** (`Escrita::DocumentoCriarRelacionada`) — **CONCLUÍDA E LIBERADA PARA PRODUÇÃO**:
   - Busca pública em `publicacao_pesquisar` na `ufrj` identificou documentos já publicados (`0003140` no processo `99079.901804/2026-29`, unidade `FCC`, veículo `Boletim de Serviço Eletrônico UFRJ (BUFRJ)`).
   - Ensaio ao vivo em `ufrj` (`FCC`, 12/12/2026):
     - Prévia (`confirmado: false`, `numero_sei: null`): `PASS` (3 req).
     - Confirmação (`--confirmar`, `confirmado: true`): `PASS` (5 req, criou `Despacho 0003255`).
     - Releitura independente da árvore (`99079.901804/2026-29`) e leitura do documento (`0003255`): confirmaram `0003255` preservando `0003140`.
     - Limpeza: `documento excluir 0003255 --confirmar` (`PASS`, 5 req) e releitura da árvore confirmando apenas `0003140`; unidade restaurada para `PR-P`.
   - `pen1`, `pen2`, `pen3`, `pen4` e `go` permanecem `NOT_RUN` / `NA` por ausência de documento publicado aberto elegível a `publicacao_gerar_relacionada`; `unb` `NOT_RUN` (timeout externo de rede).
   - `Escrita::DocumentoCriarRelacionada` promovida para `aprovada_em_treinamento() == true` em [origem_de_treinamento.rs](../../src/origem_de_treinamento.rs), tornando **todas as variantes de `Escrita`** liberadas para produção.
2. **Nível `sigiloso` e opções cadastrais avançadas**:
   - Na `pen1` (`Acesso à Informação: Demanda do e-SIC`, `043600/2026-18` / `0012692`), `optSigiloso` aparece `disabled="disabled"` tanto em `procedimento_alterar` quanto em `documento_alterar` (`documento criar --nivel sigiloso` retorna `Cadastro(NivelNaoOferecido)`).
   - Avanço identificado em `ies documento alterar`: `frmDocumentoCadastro` publica `txtNomeArvore`, `txaObservacoes` e `rdoNivelAcesso` (`optPublico` / `optRestrito`) + AJAX `hipotese_legal_select_nome_base_legal`, além de `txtDescricao`.
3. **Validação ao vivo de buscas avançadas e capacidades pendentes**:
   - Exercitar ao vivo filtros avançados (`processo buscar`, `documento buscar`), `base-conhecimento`, `documento alterar` estendido e demais operações observáveis nas instalações de treinamento.
4. **Higiene e promoções**:
   - Atualizar contratos, matrizes, testes no anti-IES e `src/origem_de_treinamento.rs` conforme os ensaios comprovados.
