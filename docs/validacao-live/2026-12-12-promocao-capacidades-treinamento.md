---
type: SEIObservation
title: Validação ao vivo e promoção de capacidades pendentes nas instalações de treinamento (12/12/2026)
description: Plano e registro vivo da validação nas instalações públicas de treinamento (pen1, pen2, pen3, pen4, ufrj, go; unb conforme disponibilidade de rede) para promover marcadores, ciclo de blocos, processo alterar, grupo-envio e documento criar com texto padrão ou modelo
---

# Validação ao vivo — avanço e promoção de capacidades (12/12/2026)

Registro vivo dos ensaios nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), em sessões privadas `0700` com arquivos `0600` fora do repositório: prévia explícita antes de cada escrita, no máximo um envio mutador com `--confirmar` (sem retry automático) e releitura independente antes de liberar para produção em [src/origem_de_treinamento.rs](../../src/origem_de_treinamento.rs). Nenhum cookie, URL assinada, `infra_hash` ou credencial é gravado ou publicado.

## Alvos em investigação

1. **Marcadores da unidade (`ies marcador criar|alterar|desativar|reativar|excluir`)**: atualmente restritos a `https://sei.test/sei`; validar o ciclo completo com limpeza sem resíduo.
2. **Ciclo de blocos de assinatura (`ies bloco disponibilizar|cancelar-disponibilizacao|concluir|reabrir|excluir|devolver`)**: atualmente restritos a `https://sei.test/sei`; validar criação, inclusão, disponibilização/cancelamento, conclusão/reabertura e exclusão.
3. **Alteração cadastral de processo (`ies processo alterar`)**: atualmente restrita a `https://sei.test/sei` (e inclusão/retirada de assunto no `pen3`); validar especificação, observação, interessados, assuntos, nível/hipótese e tipo em processos descartáveis.
4. **Alteração e exclusão de grupos de envio (`ies grupo-envio alterar|excluir`)**: atualmente restritas a `https://sei.test/sei`.
5. **Documento com texto padrão ou modelo (`ies documento criar --texto-padrao|--modelo`)**: atualmente restritos ao treinamento na prévia e indisponíveis na confirmação.

## Status inicial

- `unb` (`https://sei.treinamento.unb.br/sei`): inacessível nesta rede no levantamento inicial (`000ERR`, timeout HTTPS; `NOT_RUN`).
- `pen1`, `pen2`, `pen3`, `pen4`, `ufrj`, `go`: acessíveis (`HTTP 302` na raiz `/sei`).

## 1. `ies processo alterar` (Promovida para produção: `Escrita::ProcessoAlterar`)

Correções identificadas na validação ao vivo:
- [interessados.rs](../../src/processo_criar/interessados.rs): `.trim()` na leitura da linha de declaração `objAutoCompletarInteressadoRI1225` para suportar indentação em `procedimento_alterar`.
- [alteracao_recarga.rs](../../src/propriedades_processo/alteracao_recarga.rs): `recarregado_compativel` preserva assuntos anteriores enquanto aceita novos assuntos sugeridos pelo tipo alvo no reload (`hdnFlagProcedimentoCadastro=1`).
- [alteracao.rs](../../src/propriedades_processo/alteracao.rs): removida a recusa de perfil sintético quando `observacoes`, `interessados` ou nível `restrito` estão preenchidos no PEN3 ou nas instalações promovidas.

Matriz observada em processos descartáveis (criação, prévia, `--confirmar`, releitura independente e limpeza integral sem resíduo via `ies processo excluir`):

| Operação | pen1 | pen2 | pen3 | pen4 | ufrj | go | unb |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `--especificacao` | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
| `--observacao` e `--observacao ""` | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
| `--especificacao --observacao` | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
| `--incluir-assunto` e `--retirar-assunto` | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
| `--incluir-interessado` e `--retirar-interessado` | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
| `--nivel restrito --hipotese-legal` e `--nivel publico` | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
| `--especificacao` em processo restrito | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
| `--tipo` e `--tipo --especificacao` | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |

## 2. `ies marcador criar|alterar|desativar|reativar|excluir` (Promovidas para produção)

Escritas promovidas: `Escrita::MarcadorCriar`, `Escrita::MarcadorAlterar`, `Escrita::MarcadorDesativar`, `Escrita::MarcadorReativar` e `Escrita::MarcadorExcluir`.

Adaptações implementadas mantendo compatibilidade com a bancada sintética:
- [lista_acao.rs](../../src/marcadores_unidade_cli/lista_acao.rs): leitura da vista ativa/inativa sob `hdnMarcadoresFiltro` (incluindo vista `N` vazia no GET após reativação/exclusão do último inativo), troca/restauração S/N e derivação das ações JavaScript `acaoDesativar`, `acaoReativar` e `acaoExcluir` em `frmMarcadorLista`.
- [criar_confirmado.rs](../../src/marcadores_unidade_cli/criar_confirmado.rs) e [alterar_confirmado.rs](../../src/marcadores_unidade_cli/alterar_confirmado.rs): aceitação de `hdnInfraTipoPagina`, `hdnIdMarcador`, opção nula de `selStaIcone` e redirecionamentos `marcador_listar?...#ID-...` do SEI real.
- [estado_confirmado.rs](../../src/marcadores_unidade_cli/estado_confirmado.rs) e [excluir_confirmado.rs](../../src/marcadores_unidade_cli/excluir_confirmado.rs): execução e releitura independente em filtro S/N com restauração do filtro original.

| Operação | pen1 | pen2 | pen3 | pen4 | ufrj | go | unb |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `marcador criar` (prévia e `--confirmar`) | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
| `marcador alterar` (prévia e `--confirmar`) | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
| `marcador desativar` (prévia e `--confirmar`) | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
| `marcador reativar` (prévia e `--confirmar`) | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
| `marcador excluir` (prévia e `--confirmar`) | PASS | PASS | PASS | PASS | PASS | PASS | NOT_RUN |
