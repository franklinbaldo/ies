---
type: Guide
title: Matriz de derivação das capacidades da CLI IES
description: Cruzamento dos comandos declarados, código executável, evidências e lacunas reais
---

# Matriz de derivação da CLI — implementar antes de ampliar

Esta matriz parte do inventário de 2026-11-04 (`52be0e1`). A revisão
de 2026-12-06 cobre a lupa, a exportação integral de PDF, a criação de
processos, o editor e o estado de marcadores. As outras linhas registram
o escopo e os resultados das auditorias anteriores.

[Despacho da CLI](../src/main.rs) · [Contrato público](../contracts/cli.md) ·
[Matriz de evidências](../contracts/evidencias/README.md) ·
[Requisições por operação](performance/matriz-requisicoes.md) ·
[Política de acesso](interfaces/acesso-por-instalacao.md) ·
[Roadmap #56](https://github.com/franklinbaldo/ies/issues/56)

## Regra de priorização

**Primeiro entregar o que a CLI já promete.** Não criar novos verbos,
subcomandos, opções, modos opt-in ou versões de replay apenas para substituir
um caminho já declarado e ainda sem implementação real. Cada PR de capacidade
deve identificar o comando **existente**, seu caminho no despacho, o resultado
atual, a lacuna eliminada e o ensaio que a demonstra. Mudanças fundamentais
de sintaxe exigem proposta antes/depois e decisão do proprietário; esta matriz
não altera o contrato público nem impede correções de segurança necessárias.

### Estado do código

- **INTEGRADO** indica que a `main` executa o fluxo descrito na linha.
- **PARCIAL WEB** indica que o código executa parte do contrato Web.
- **LOCAL** indica uma operação de infraestrutura local.
- **PARCIAL LOCAL** indica que o código atende apenas à parte local do contrato.
- **STUB** indica que o despacho reconhece o comando e recusa a operação.
- **PENDENTE PR** indica que a mudança aguarda integração.

### Evidência de comportamento

Registre o resultado por cenário e instalação. Um teste de ponta a ponta no
anti-IES verifica o comportamento da CLI na bancada. O replay verifica o
código contra respostas gravadas. Uma sessão manual de treinamento registra
o comportamento do SEI. Um ensaio da CLI em treinamento verifica o caminho
completo contra aquela instalação. Cada resultado cobre apenas o cenário
executado. Use `NOT_RUN` para ensaios pendentes.

A [jornada no terminal no PEN3](validacao-live/2026-12-08-pen3-jornada-hit.md)
registra a leitura da caixa até o documento e a conferência dos recibos
de inclusão, assinatura e tramitação na saída padrão.

## Cobertura das operações mapeadas

A `main` tem **125 de 125 operações de referência com um fluxo executável** (100%).
Veja as [evidências das operações integradas após a linha de base](matriz-derivacao-cli-evidencias-da-expansao.md).

Na linha de base `84611e17` de 7 de dezembro de 2026, o IES tinha
**63 de 125 operações com um fluxo executável** (50,4%). Em pelo
menos 42 operações havia um cenário com sucesso documentado da CLI
em treinamento. O alvo de 100% usa as 125 operações de referência.
[Índice de evidências](../contracts/evidencias/README.md) ·
[Ensaios da CLI](validacao-live/)

A contagem parte das 138 entradas distintas do índice. Exclui oito
operações de repositório, três de índice local e dois agregados.
`bloco.listar` está representada por `unidade.listar_blocos`. A
aplicação e a retirada de marcador já representam `processo.marcar`.
Uma operação pontua quando o código integrado executa pelo menos um
cenário do contrato. Para uma escrita, a prévia sozinha não pontua.
Registre em cada fatia o que passou na bancada, o replay de respostas
originais e o ensaio da CLI em treinamento. Novos cenários da mesma
operação ampliam a cobertura dela uma única vez na contagem.

| Família | Com fluxo / total | Operações sem fluxo na main |
| --- | --- | --- |
| `assunto` | 1 / 1 | — |
| `bloco` | 11 / 11 | — |
| `cadastro` | 1 / 1 | — |
| `contato` | 1 / 1 | — |
| `documento` | 24 / 24 | — |
| `grupo_acompanhamento` | 3 / 3 | — |
| `grupo_bloco` | 3 / 3 | — |
| `grupo_contato` | 4 / 4 | — |
| `grupo_email` | 4 / 4 | — |
| `grupo_envio` | 4 / 4 | — |
| `marcador` | 8 / 8 | — |
| `processo` | 29 / 29 | — |
| `sessao` | 1 / 1 | — |
| `texto_padrao` | 4 / 4 | — |
| `unidade` | 24 / 24 | — |
| `usuario` | 3 / 3 | — |

## Regressões de transições

| Jornada | Cenário verificado | Evidência |
| --- | --- | --- |
| Criação, tramitação e comentário documental | A CLI mantém as confirmações existentes ao distinguir falhas antes e depois da chamada ao transporte. | [PR #1655](https://github.com/franklinbaldo/ies/pull/1655) · [criação causal](https://github.com/franklinbaldo/ies/actions/runs/48686328133) · [tramitação](https://github.com/franklinbaldo/ies/actions/runs/48686328159) · [comentário](https://github.com/franklinbaldo/ies/actions/runs/48686328432) |
| Base de Conhecimento | O teste do leitor recusa aviso de busca vazia com contador positivo. A bancada cobre a abertura de artigo e a busca vazia. Replay privado novo: `NOT_RUN`. | [PR #1656](https://github.com/franklinbaldo/ies/pull/1656) · [bancada](https://github.com/franklinbaldo/ies/actions/runs/48686730747) |
| Atribuição e retirada de marcador | A recusa de validação conserva a mensagem e a releitura. Os testes sintéticos exercitam recusa com efeito observado e falha sem confirmação. | [PR #1657](https://github.com/franklinbaldo/ies/pull/1657) · [replay](https://github.com/franklinbaldo/ies/actions/runs/48687356749) |
| Acompanhamento especial | Uma exclusão antiga deixa intacto o acompanhamento incluído depois. Os testes da bancada cobrem concorrência, migração e a repetição do POST na rota do anti-IES. | [PR #1658](https://github.com/franklinbaldo/ies/pull/1658) · [replay](https://github.com/franklinbaldo/ies/actions/runs/48688231029) |
| Relacionamento, anexação e movimentação | A ação de inclusão do vínculo precisa identificar a origem. Os três fluxos registram a fase da tentativa. | [PR #1660](https://github.com/franklinbaldo/ies/pull/1660) |
| Tipos de processo | Catálogo marcado completo sem opções é recusado. O replay de Goiás cobre a expansão para o catálogo completo. | [PR #1661](https://github.com/franklinbaldo/ies/pull/1661) |
| Conclusão | A recusa explícita prevalece mesmo se a unidade já saiu na releitura. Os testes cobrem o POST e o GET mutador. | [PR #1662](https://github.com/franklinbaldo/ies/pull/1662) |
| Prazo | Na bancada, uma data impossível recebe recusa e preserva o estado SQLite anterior. | [PR #1663](https://github.com/franklinbaldo/ies/pull/1663) |
| Inclusão em vários processos | O erro do lote preserva os documentos observados e os destinos sem prova. | [Contrato](../contracts/cli/documento-incluir.md) |

## Base de Conhecimento

A pesquisa e a abertura de artigos da Base de Conhecimento têm
[registros da UFRJ e do PEN3](validacao-live/2026-12-08-base-conhecimento-ufrj-pen3.md).
Veja o [contrato da consulta](../contracts/cli/base-conhecimento-buscar.md).

## Busca de assunto e contato

`ies assunto buscar TERMO` e `ies contato buscar TERMO` consultam
o autocomplete da tela de pesquisa. A CLI retorna todas as sugestões
na ordem da resposta. Os testes da CLI com o anti-IES e o replay do
PEN3 passaram. A gravação oferece oito assuntos, sete contatos e
zero para outro termo de contato. O replay usa um termo de ensaio.
O ensaio da CLI em treinamento segue `NOT_RUN`.
[PR #1076](https://github.com/franklinbaldo/ies/pull/1076) ·
[CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47825325472) ·
[Replay do PEN3](https://github.com/franklinbaldo/ies/actions/runs/47825324073)

## Histórico das fatias de escrita do processo

As [notas de handoff](matriz-derivacao-cli-handoffs.md) registram o estado
das fatias na época de cada entrega.

## Capacidades por comando

| Comando existente | Estado na main | Comportamento | Evidência e pendências | Referência |
| --- | --- | --- | --- | --- |
| Processos | Veja a [matriz de processo](matriz-derivacao-cli-processo.md) | | | |
| `ies documento DOC`, `salvar`, `buscar`, `assinar` | ver a [matriz de documento](matriz-derivacao-cli-documento.md) | | | |
| Caixa, sessão e retornos da unidade | Veja a [matriz da unidade](matriz-derivacao-cli-unidade.md) | | | |
| Blocos internos, de assinatura e de reunião | Veja a [matriz de blocos](matriz-derivacao-cli-bloco.md) | | | |
| `ies unidade listar [--atualizar]` | **INTEGRADO** (#244, #974, #981) | A CLI lê a lupa (4 GET + 1 POST por página) e grava um snapshot transacional por instalação e unidade ativa no SQLite. | Contra o anti-IES, a CLI gravou o snapshot de uma página da UnB e o de duas páginas no cenário de GO (51 unidades sintéticas). O replay leu as 274 páginas de GO e conferiu a primeira e a última páginas projetadas. Em treinamento, a CLI listou 14 unidades na UnB e 13.671 em GO. | [contrato](../contracts/cli/unidade-listar.md) · [E2E UnB](https://github.com/franklinbaldo/ies/pull/974) · [E2E GO](https://github.com/franklinbaldo/ies/pull/981) · [replay](https://github.com/franklinbaldo/ies/actions/runs/47675554681) · [treinamento](validacao-live/2026-11-05-unidades-falhas-contadas.md) |
| `ies unidade pesquisar TERMO` | **INTEGRADO** (#244, #974, #981) | A CLI pesquisa sem acento e prioriza a sigla exata. Se falta snapshot, consulta a lupa. Use o resultado para localizar siglas. O envio consulta os destinos publicados no próprio formulário de tramitação. | Pesquisa após atualização com zero HTTP no anti-IES (UnB e GO) e em treinamento (UnB e GO). O teste de GO encontrou a unidade da segunda página. | [contrato](../contracts/cli/unidade-pesquisar.md) · [E2E UnB](https://github.com/franklinbaldo/ies/pull/974) · [E2E GO](https://github.com/franklinbaldo/ies/pull/981) · [treinamento](validacao-live/2026-11-05-unidades-falhas-contadas.md) |
| `ies marcador desativar\|reativar --id ID [--confirmar]` | **INTEGRADO**, bancada sintética (#969) | Prévia, um POST de transição e releitura independente da lista na bancada. | A PR passou no CI Rust com o teste da bancada. Equivalência com a ação do SEI e ensaio em treinamento: `NOT_RUN`. | [contrato](../contracts/cli/marcador-estado.md) · [PR #969](https://github.com/franklinbaldo/ies/pull/969) |
| `ies marcador excluir --id ID [--confirmar]` | **INTEGRADO**, bancada sintética (#984) | A CLI confere unidade, ID, nome e estado, envia um POST e relê a lista. A confirmação exige que só o ID solicitado tenha desaparecido. | O CI Rust passou com os cenários de exclusão confirmada, resposta sem efeito e releitura indisponível. Equivalência com a ação do SEI e ensaio em treinamento: `NOT_RUN`. | [contrato e recuperação após efeito incerto](../contracts/cli/marcador-excluir.md) · [PR #984](https://github.com/franklinbaldo/ies/pull/984) · [CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47678990162) |
| `ies marcador listar [--inativos]` | **INTEGRADO**, bancada e replay (#1072) | Lê catálogo misto ou vista S/N correspondente em dois GETs; na vista oposta, troca e restaura o filtro persistente em seis requisições, sem modificar o catálogo. | E2E confirma S→N vazio→S e estado SQLite final. Replay focal passou para Goiás, PEN2, PEN3, PEN4 e UFRJ: derivação do formulário, respostas ao POST e GETs independentes; zero comprovado pelo POST, não pelo GET vazio isolado. Ensaio da troca pela CLI em treinamento: `NOT_RUN`. | [contrato](../contracts/cli/marcador-listar.md) · [PR #1072](https://github.com/franklinbaldo/ies/pull/1072) · [bancada](https://github.com/franklinbaldo/ies/actions/runs/47829934094) · [replay](https://github.com/franklinbaldo/ies/actions/runs/47829923878) |
| `ies marcador listar-processos --id ID [--categoria recebidos\|gerados --pagina N]` | **INTEGRADO**, bancada e treinamento de Goiás (#1015) | A CLI aplica o filtro, lê a primeira página da visão R ou navega à página solicitada da categoria e restaura o filtro anterior. Confere a restauração por GET da visão por marcadores. | Em Goiás, o navegador gravou os POSTs de aplicar, paginar e restaurar. A CLI de `abc81355` confirmou a página 2 de recebidos, com dez linhas na faixa 11–20 de 186, e o filtro restaurado. A bancada reproduz os três corpos com valores sintéticos nos campos transitórios. | [contrato](../contracts/cli/marcador-listar-processos.md) · [PR #1015](https://github.com/franklinbaldo/ies/pull/1015) · [captura e ensaio de Goiás](validacao-live/2026-12-06-go-filtro-marcador-post.md) |
| `ies grupo-envio excluir ID [--confirmar-previa ARQUIVO]` | **INTEGRADO**, bancada sintética (#966) | A CLI confere a prévia contra o estado do grupo, envia um único POST de exclusão e relê a lista da unidade para verificar o resultado. | O CI Rust passou com os testes de exclusão, prévia obsoleta e retorno incerto sem repetição. Equivalência com o POST do SEI e ensaio em treinamento: `NOT_RUN`. | [PR #966](https://github.com/franklinbaldo/ies/pull/966) · [CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47674733708) |
| `ies indice caminho` | **LOCAL** | Descobre o arquivo SQLite sem abrir banco ou enviar pedidos Web | Testes sintéticos no CI | [contrato](../contracts/cli/indice-caminho.md), [decisão](decisoes/indice-caminho.md) |
| `ies status` | **LOCAL**, diagnóstico Web limitado | Metadados/validação local de arquivos; GET opt-in do Controle | Não é login, certificação da sessão remota ou teste de permissões; evitar expandir flags antes das capacidades | [código](../src/status_cli.rs) |
| `ies setup` | **LOCAL** | Registra caminhos privados sem copiar credenciais | Não automatiza login, renovação ou troca de unidade; ampliar apenas se indispensável às operações já declaradas | [código](../src/configuracao.rs) |
| `ies login [--forcar]` | **PARCIAL WEB** (decisão do proprietário, 02/11/2026) | Login pela tela servida da raiz (SIP e módulo de Goiás), credenciais em arquivo `0600`, órgão exato, `hdnAcao` e botão observados, Painel pelo link do menu, gravação atômica por geração sob lock; sessão válida: 1 GET | Live PASS UnB, PEN1, PEN3, PEN4, UFRJ e GO; PEN2 bloqueada pelo ambiente (503, 403 do Cloudflare); mensagem real de credencial recusada. **Relogin único nas 9 leituras** (#200): só depois de `pagina_de_login_recebida_no_controle` ou `sessao_encerrada_rode_ies_login`, credenciais do mesmo arquivo, geração conferida sob o lock (outro processo já relogou: sem login), uma releitura do início, `relogin: true` e o login somado em `requisicoes`; escrita e prévia nunca relogam. Live PEN4 PASS com sessão desconhecida pelo servidor (9 pedidos) e geração trocada (2 pedidos); vencimento natural NOT_RUN; 302 do Controle para o login da instalação é sessão encerrada (live PEN4 PASS, 8 pedidos) ([live](validacao-live/2026-11-05-relogin.md)) | [contrato](../contracts/cli/sessao-login.md), [relogin](decisoes/sessao-login/relogin-de-leitura.md) |
| `ies esquema` | **PARCIAL LOCAL** | Lista nomes de comandos e versão | Entregar contrato/esquema útil se necessário, usando o comando existente; não criar outro inventário de comandos | [código](../src/esquema_cli.rs) |
| ~~`ies replay CENARIO`~~ | **RETIRADO** da CLI (05/11/2026) | O replay das cassettes são os testes `#[ignore]` do acervo, pelos leitores dos comandos acima; `scripts/replay` os lista e executa | Não volta à CLI; o binário de produção não liga `zip` nem `sha1` | [decisão](decisoes/acervo/replay-fora-da-cli.md) · [cassettes](cassettes.md#replay-do-acervo) |

## Próximas provas

- **Editor.** Em Goiás, capture o HTML das seções antes da edição e
  confronte os valores com o POST e a releitura. Depois execute a CLI
  contra o SEI de treinamento. Cubra a edição de documento assinado em
  um cenário próprio.
- **PDF integral.** Execute a CLI no SEI de Goiás e confira os
  documentos no PDF baixado. Em outro cenário, grave um ZIP seletivo
  e confira seu inventário.

O [ciclo de cassettes](anti-ies/ciclo-cassettes.md) orienta a validação
do IES e do anti-IES a partir da mesma observação.

## Histórico e transição para a base #206

As fatias #57, #58, #59, #60, #61, #88, #171 e as escritas de processo
não são mais stubs do roadmap inicial. A árvore, pesquisa, documento
interno/externo, lista de versões, unidade e escritas estão descritos na
tabela e nas matrizes específicas. Histórico das decisões anteriores
permanece rastreável no Git e nos relatórios de validação vinculados.
A PR #193 integrou o envio e a assinatura ao vivo; a #206 ampliou
esses ensaios, o relogin e a troca de unidade.

**Distinguir estado da main de validação live.** `PARCIAL WEB` pode
significar capacidade já escrita em instalações específicas, não
cobertura universal. `NOT_RUN` nunca vira `PASS` por CI ou replay.

**Critério de contagem:** **20 caminhos operacionais** na
`main@52be0e1`: 6 de unidade (incluindo `trocar`, #205), 4 de
documento, 5 de processo, mais `status`, `setup`, `login`,
`esquema` e `replay`. Excluem-se os agrupadores `ies processo`,
`ies documento` e `ies unidade` isolados, que exibem ajuda.
Flags e projeções não criam caminho independente. As 129 operações
históricas do Todos não correspondem a 129 comandos IES.

## Dependências após #193 e #206

```text
sessão Web autenticada -> Controle/índice -> árvore, listas e pesquisa
          |                      |                 |
          |                      |                 +-> documento atual/versões (#60/#88)
          |                      |                         +-> salvar editor (#862)
          |                      +-> processo enviar/concluir/reabrir (escritas existentes)
          +-> relogin nas leituras (#200) / unidade trocar (#205)
documento assinar (#174) -> árvore + assinatura + verificação posterior
cópia/versão do documento (#204) -> ajuste de formato/semântica (#207)
```

O relogin é **uma única recuperação nas leituras** depois das recusas
tipadas de sessão; prévia e escrita não relogam. Trocar unidade é
**escrita do estado da sessão**, com PR e ensaio próprio, e
invalida os links assinados da unidade anterior. GET e POST
são classificados pelo efeito observado, não pelo verbo HTTP.

## Fila histórica após #193 e #206

1. **#207** — concluir o desenho já aprovado de cópia HTML
   versionada/idempotente; `DOC.vN.txt` da #204 **será
   substituído pela #207**. Não expandir nomes ou contratos aqui.
2. **#89** — observar editor SEI 4/5 e, somente após evidência
   e decisão, implementar salvar com recusa anterior ao editor
   para assinado, confirmação e reconciliação.
3. **#60/#88** — fechar lacunas de documento e versão por
   instalação com evidência específica; `#61` cobre a pesquisa
   já funcional e aguarda eventuais filtros observados.
4. **#172/#173/#174** — ampliar ensaios live e casos de recusa
   de concluir/reabrir, enviar e assinar; **não** refazer o
   que já passou: enviar escrita **PASS UFRJ, UnB e PEN1**,
   assinar escrita **PASS PEN1 e UnB**.
5. **#200/#205** — relogin já presente nas leituras, com
   vencimento natural não observado; `unidade trocar` presente,
   **live PASS UFRJ**, outras instalações `NOT_RUN`.
6. **#183–#188/#201** — auditoria de infraestrutura e limites
   HTTP como trilha transversal, sem introduzir novos verbos.

Acompanhe a fila de integração no [roadmap #56](https://github.com/franklinbaldo/ies/issues/56)
e valide mudanças seguindo as [instruções do repositório](../AGENTS.md)
e a [política de CI](ci.md).
