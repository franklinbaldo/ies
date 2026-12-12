---
type: SEIObservation
title: Avanço e promoção de capacidades do IES em instalações de treinamento (12/12/2026)
description: Resultados da validação ao vivo nas instalações públicas de treinamento (pen1, pen2, pen3, pen4, ufrj, go, unb), correções de compatibilidade SEI 5.0/RI1225 e promoção para produção
---

# Avanço e promoção de capacidades do IES (12/12/2026)

Ensaios realizados nas instalações públicas de treinamento configuradas em [credenciais públicas](../interfaces/credenciais-de-treinamento.md) (`pen1`, `pen2`, `pen3`, `pen4`, `ufrj`, `go`; `unb` registrada como `NOT_RUN` por timeout de conexão externo ao IES) usando sessões descartáveis, prévia seguida de uma única confirmação `--confirmar` e releitura independente.

## Resumo das capacidades promovidas para produção

Todas as 13 variantes abaixo passaram a retornar `true` em `Escrita::aprovada_em_treinamento` (`src/origem_de_treinamento.rs`), permitindo uso fora das origens de treinamento:

| Capacidade | `pen1` | `pen2` | `pen3` | `pen4` | `ufrj` | `go` | `unb` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `grupo-bloco criar/alterar/excluir` | PASS (id 10) | PASS (id 4) | PASS (id 3) | PASS (id 3) | PASS (id 21) | PASS (id 76) | NOT_RUN (timeout) |
| `grupo-contato criar/alterar/excluir` | PASS (id 3) | PASS (id 2, 3) | PASS (id 7) | PASS (id 3, 4) | PASS (id 4, 5) | MenuNaoOferecido | NOT_RUN (timeout) |
| `bloco anotar` e `bloco retirar` | PASS (bloco 69) | PASS (bloco 11) | PASS (bloco 18) | PASS (bloco 9) | PASS (bloco 502) | PASS (bloco 275415) | NOT_RUN (timeout) |
| `documento agendar-publicacao` / `cancelar-publicacao` | PASS (`0012638`, id 1) | PASS (`0002197`, id 2) | PASS (`0001098`, id 1) | PASS (`0000949`, id 1) | PASS (`0003225`, id 24) | Sem `Portaria` / sem cargo de assinatura (`cargos: []`) | NOT_RUN (timeout) |
| `documento enviar-email` | PASS (`0012637` → `0012640`) | PASS (`0002197` → `0002198`) | `EnvioDeEmailIncerto` (releitura sem nova correspondência) | PASS (`0000949` → `0000950`) | PASS (`0003226` → `0003227`) | Sem documento assinado (`cargos: []`) | NOT_RUN (timeout) |
| `documento liberar-assinatura-externa` / `cancelar-assinatura-externa` | 0 usuários externos cadastrados | 0 usuários externos cadastrados | 0 usuários externos cadastrados | 0 usuários externos cadastrados | PASS (`0003226`, id `95`, `jo@ze.com`) | Apenas e-mail de terceiro real; não liberado | NOT_RUN (timeout) |

Permanece restrita ao treinamento (`aprovada_em_treinamento() == false`):

- `ies documento criar-relacionada`: nos documentos recém-agendados (`0012638` no `pen1`), o SEI ainda não havia efetivado publicação passada e recusou com `O documento não oferece criação relacionada.`; segue exigindo origem de treinamento/bancada até validação ao vivo em documento efetivamente publicado.

## Divergências corrigidas durante os ensaios ao vivo

1. **SEI 5.0 (`pen1`..`pen4`) — `documento enviar-email`**:
   - A árvore (`arvore_visualizar`) passou a declarar `var linkDocumentoEnviarEmail = 'controlador.php?acao=documento_enviar_email&...';` e `infraAbrirJanelaModal(linkDocumentoEnviarEmail, ...)` em vez de `abrirJanela('...', ...)`. Corrigido em `src/tela_html/javascript/confirmacao_exclusao.rs` (`variaveis_ativas_inline`) e `src/documento_email/web.rs`.
   - O seletor `selDe` serve valores no formato `ORGAO/Unidade <email>` (e texto ofuscado pelo Cloudflare), tanto em `pen1..pen4` quanto na `ufrj`. `conferir_remetente_e_campos` em `src/documento_email/web.rs` passou a casar o e-mail entre `<...>` e enviar o `value` completo da opção escolhida.
2. **Autocomplete de contatos `RI1225` (`pen2`, `pen4`, `ufrj`) — `grupo-contato`**:
   - O endpoint `contato_auto_completar_contexto_RI1225` retorna `<itens></itens>` vazio quando `palavras_pesquisa` contém diacríticos ou sufixo ` (SIGLA)`. `src/unidade_grupos_contatos/criacao/contato.rs` passou a tentar uma segunda consulta normalizada (`sem_diacriticos` e remoção de sigla final) quando a primeira volta vazia, validando em `pen2` (`"Academia Brasileira de Ciências"`), `pen4` (`"Agência Nacional de Mineração"`) e `ufrj` (`"Administração Central (ADCENTRAL)"`).
3. **Agendamento e listagem de publicações (`pen1`..`pen4`, `ufrj`)**:
   - Em `frmPublicacaoCadastro` (`pen1`), `selVeiculoIO` oferece `<option value="1">DOU</option>` sem estar selecionado enquanto `<option value="null" selected>` permanece ativo. `src/documento_publicacoes/agendamento.rs` passou a verificar apenas opções não nulas com atributo `selected`.
   - `ies documento listar-publicacoes --json` (`src/documento_publicacoes.rs`) passou a incluir o campo opcional `id` lido da caixa de seleção da linha para viabilizar `documento cancelar-publicacao --publicacao ID`.
4. **Assinaturas externas (`pen1`..`pen4`, `ufrj`)**:
   - No SEI 5.0, quando não há liberações, `<div id="divInfraAreaTabela"></div>` vem vazio sem `<table>` e sem `hdnInfraNroItens`; `src/documento_assinaturas_externas.rs` passou a devolver lista vazia conferindo apenas formulário e escopo.
   - Em `src/documento_assinaturas_externas/liberacao_oferta.rs`, `--de` também casa `<email>` dentro de `value="... <email>"` diante da ofuscação de e-mails na tela.
