---
type: SEIObservation
title: "Promoção de cinco escritas: ensaio nas instalações de treinamento"
description: "Ensaio de 05/12/2026 de processo acompanhar --deixar, processo comentar, bloco criar, documento incluir-externo em lote e processo enviar múltiplo em PEN1-4, UFRJ e GO (PASS; UnB NOT_RUN por timeout TCP)"
---

# Promoção de cinco escritas — 05/12/2026

**Regra:** a aprovação para produção exige ensaio nas instalações de
treinamento (`src/origem_de_treinamento.rs`). Bloqueio de rede externo ao IES
fica registrado como `NOT_RUN` e não impede a promoção quando todas as
instalações alcançáveis passam.

**UnB (`NOT_RUN`):** `https://sei.treinamento.unb.br/sei` apresentou timeout de
conexão TCP (5002 ms e 15 s) a partir da VM de execução.

**Contas e sessões:** credenciais públicas documentadas em
[credenciais de treinamento](../interfaces/credenciais-de-treinamento.md),
com arquivos de sessão privados `0700`/`0600` fora do repositório (`/tmp`),
removidos ao final. Nenhum segredo, cookie, senha ou `infra_hash` foi
registrado.

**Protocolo em todas as escritas:** prévia -> único `--confirmar` (zero retry
após POST) -> releitura independente via CLI para comprovar o efeito persistido.

## Resultado por escrita

| Escrita | UnB | PEN1 | PEN2 | PEN3 | PEN4 | UFRJ | GO | Decisão |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `processo acompanhar --deixar` | NOT_RUN | PASS | PASS | PASS | PASS | PASS | PASS | **promovida** |
| `processo comentar` (0→1 e 1→2) | NOT_RUN | PASS | PASS | PASS | PASS | PASS | PASS | **promovida** |
| `bloco criar` | NOT_RUN | PASS | PASS | PASS | PASS | PASS | PASS | **promovida** |
| `documento incluir-externo` (lote, 2 PDFs) | NOT_RUN | PASS | PASS | PASS | PASS | PASS | PASS | **promovida** |
| `processo enviar` (2 destinos `--para`) | NOT_RUN | PASS | PASS | PASS | PASS | PASS | PASS | **promovida** |

## Correções realizadas antes da aprovação

1. **`processo acompanhar --deixar`** (`src/processo_acompanhar/exclusao.rs`,
   `src/processo_acompanhar/fluxo/retirada.rs`):
   - A página `acompanhamento_gerenciar` real do SEI publica `acaoExcluir(...)` e
     `acaoExclusaoMultipla()`, ambas referenciando `frmGerenciarAcompanhamento.action`.
     O leitor passou a isolar o bloco `function acaoExcluir(...)`.
   - Ao excluir o último acompanhamento restante (`antes.len() == 1`), o GET de
     releitura em `acompanhamento_gerenciar` retorna `302` validado para
     `acompanhamento_cadastrar` no mesmo processo; o fluxo agora segue esse
     redirecionamento verificado e comprova que o grupo solicitado deixou de
     existir na tabela de cadastro.
2. **`processo comentar` e `processo comentarios`** (`src/processo_comentar_web.rs`,
   `src/processo_comentarios_web.rs`, `crates/anti-ies/src/processo_comentarios.rs`):
   - Em processos sem comentários (0 registros), `GET comentario_listar` retorna
     `302` para `comentario_cadastrar` do mesmo processo. Tanto a leitura
     (`ies processo comentarios`) quanto a escrita (`ies processo comentar`)
     passaram a validar e seguir esse redirecionamento específico, mantendo
     recusa fechada para qualquer outro `302` ou formulário inválido.

## Processos e resíduo

| Instalação | Unidade | Processo usado | Resíduo gerado |
| --- | --- | --- | --- |
| PEN1 | TESTE | `043509/2026-94` | acompanhamento id `39` removido; 2 comentários; bloco `66`; externos `0012557`, `0012558` (`Anexo`); aberto também em `TESTE_1_1` e `TESTE_1_2` |
| PEN2 | TESTE | `98290.000155/2026-70` / `48610.200074/2024-78` | acompanhamento removido; 1 comentário em `…0155`; bloco `9`; externos `0002179`, `0002180`; `…0074` aberto também em `TESTE_1_1` e `TESTE_1_2` |
| PEN3 | TESTE | `98390.000105/2026-64` / `98390.000103/2026-75` | acompanhamento removido; 1 comentário em `…0105`; bloco `16`; externos `0001081`, `0001082`; `…0103` aberto também em `TESTE_1_1` e `TESTE_1_2` |
| PEN4 | TESTE | `98490.000128/2026-41` / `98490.000125/2026-15` | acompanhamento removido; 1 comentário em `…0128`; bloco `7`; externos `0000933`, `0000934`; `…0125` aberto também em `TESTE_1_1` e `TESTE_1_2` |
| UFRJ | FCC | `99079.900355/2026-00` | acompanhamento removido; 1 comentário; bloco `495`; externos `0003172`, `0003173`; aberto também em `PR-A` e `PR-P` |
| GO | CGE/GETEC-18153 | `202611867000151` | acompanhamento removido; 1 comentário; bloco `275405`; externos `8448607`, `8448608` (`Modelo para teste de numeração`); aberto também em `SEAD/CDE-09516` e `DETRAN/GECONT-18166` |
