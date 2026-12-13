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
2. **Extensão cadastral de `ies documento alterar` — CONCLUÍDA E LIBERADA EM 6/6 INSTALAÇÕES (`12/12/2026`)**:
   - Ampliado `ies documento alterar` para editar, isoladamente ou em conjunto em um único POST: `--descricao`, `--observacao` (`txaObservacoes`, normalização LF na comparação/leitura e CRLF no POST, `""` para limpar), `--nome-arvore` (`txtNomeArvore`, até 50 UTF-16, `""` para limpar) e `--nivel <publico|restrito>` com `--hipotese-legal ID#NOME` via AJAX `hipotese_legal_select_nome_base_legal` (e retorno a público limpando a hipótese), mantendo retrocompatibilidade integral quando apenas `--descricao` é informado.
   - Migração `0094_documento_alteracao_cadastral.sql` (sobre `sim_documento_nivel` da `0093_documento_nivel.sql`) do `iesei`, simulador atualizado no `anti-ies` ([documento_alterar.rs](../../crates/anti-ies/src/documento_alterar.rs)) e nova suíte CLI ([alterar_cadastro.rs](../../tests/aies_documento_criar_cli/alterar_cadastro.rs)).
   - **Ensaio ao vivo completo (prévia, confirmação combinada com `--nivel restrito`, releitura independente `--com-propriedades`, no-op `sem_alteracao`, retorno a `publico` limpando texto, exclusão/conclusão):**
     - `pen1` (`TESTE`, `043600/2026-18` / `0012692`): `PASS` (hipótese `4`, `Despacho`).
     - `pen2` (`TESTE`, `98290.000185/2026-86` / `0002221`): `PASS` (hipótese `1`, `Despacho`).
     - `pen3` (`TESTE`, `98390.000133/2026-81` / `0001119`): `PASS` (hipótese `1`, `Despacho`).
     - `pen4` (`TESTE`, `98490.000153/2026-24` / `0000972`): `PASS` (hipótese `1`, `Despacho`).
     - `ufrj` (`PR-P`, `99079.901863/2026-05` / `0003256`): `PASS` (hipótese `6`, `Despacho`).
     - `go` (`CGE/GETEC-18153`, `202611867000206` / `8449045`): `PASS` (hipótese `24`, `Modelo para teste de numeração`).
     - `unb`: `NOT_RUN` (timeout externo).
3. **Verificação de `--nivel sigiloso` e leituras avançadas em treinamento**:
   - Na `pen1` (`Acesso à Informação: Demanda do e-SIC`, `043600/2026-18` / `0012692` e outros 5 tipos administrativos/correcionais amostrados), `optSigiloso` é servido com `disabled="disabled"` tanto em `procedimento_gerar`/`procedimento_alterar` quanto em `documento_alterar` (`documento criar --nivel sigiloso` recusa corretamente com `Cadastro(NivelNaoOferecido)` antes de qualquer escrita).
   - Leituras avançadas validadas ao vivo em `12/12/2026`: `ufrj` `base-conhecimento buscar "teste" --abrir 21` (`PASS`, 6 itens e artigo lido), `pen1` `processo buscar --unidade-geradora TESTE` (`PASS`, `2017` em 3 req), `processo buscar --assunto 991` (`PASS`, `975` em 3 req), `documento buscar --observacao Obs` (`PASS`, `19` em 2 req) e `documento buscar --tipo-documental gerados --de 12/12/2026 --ate 12/12/2026` (`PASS`, `29` em 2 req).
4. **Higiene e promoções**:
   - Contratos ([documento-criar-relacionada.md](../../contracts/cli/documento-criar-relacionada.md), [documento-alterar.md](../../contracts/cli/documento-alterar.md), [cli.md](../../contracts/cli.md)), matriz ([matriz-derivacao-cli-documento-cadastro.md](../matriz-derivacao-cli-documento-cadastro.md)), testes no anti-IES e [origem_de_treinamento.rs](../../src/origem_de_treinamento.rs) atualizados. Todos os processos e documentos descartáveis foram concluídos/excluídos e o diretório temporário local removido ao final.
