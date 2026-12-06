---
type: Guide
title: Matriz de derivação das capacidades da CLI IES
description: Cruzamento dos comandos declarados, código executável, evidências e lacunas reais
---

# Matriz de derivação da CLI — implementar antes de ampliar

**Base:** inventário histórico de 04/11/2026 (`52be0e1`), com revisão
parcial em 06/12/2026 (`9fa47f01`). As linhas revistas cobrem criação
e exportação de processos, editor de documentos, lupa e índice local. Fontes: [superfície Clap e despacho](../src/main.rs),
[contrato público](../contracts/cli.md), [matriz de evidências](../contracts/evidencias/README.md),
[política de acesso](interfaces/acesso-por-instalacao.md) e
[roadmap #56](https://github.com/franklinbaldo/ies/issues/56).

## Regra de priorização

**Primeiro entregar o que a CLI já promete.** Não criar novos verbos,
subcomandos, opções, modos opt-in ou versões de replay apenas para substituir
um caminho já declarado e ainda sem implementação real. Cada PR de capacidade
deve identificar o comando **existente**, seu caminho no despacho, o resultado
atual, a lacuna eliminada e o ensaio que a demonstra. Mudanças fundamentais
de sintaxe exigem proposta antes/depois e decisão do proprietário; esta matriz
não altera o contrato público nem impede correções de segurança necessárias.

**Estados distintos:**
- **STUB**: caminho reconhecido, mas cai em `nao_implementado` ou recusa
  expressamente a operação remota pedida.
- **PARCIAL LOCAL**: opera arquivos/capturas privadas ou prévias, sem
  execução remota da capacidade de domínio.
- **PARCIAL WEB**: há transporte Web limitado no código, mas sem atender
  todo o contrato. Não é sinônimo de validação live.
- **LOCAL**: operação local de infraestrutura realmente implementada;
  não é uma capacidade SEI Web autenticada.
- **PENDENTE PR**: proposta fora da `main`; **não** computar como entregue.

## Fatias WIP de escrita do processo

As notas de handoff das fatias em andamento (#247, #257, #258, #259, #269)
estão na [matriz das fatias WIP](matriz-derivacao-cli-handoffs.md).

## Capacidades por comando

| Comando existente | Estado na main | Já demonstra | Falta implementar, sem novo comando/flag | Referência |
| --- | --- | --- | --- | --- |
| Processos | Veja a [matriz de processo](matriz-derivacao-cli-processo.md) | | | |
| `ies documento DOC`, `salvar`, `buscar`, `assinar` | ver a [matriz de documento](matriz-derivacao-cli-documento.md) | | | |
| `ies unidade listar-processos`, `colunas`, `recebidos`, `gerados`, `atual` | ver a [matriz da unidade](matriz-derivacao-cli-unidade.md) | | | |
| `ies unidade listar [--atualizar]` | **INTEGRADO** (#244) | Leitura completa da lupa (4 GET + 1 POST/página), snapshot transacional SQLite, consulta guardada sem rede | Replay histórico UnB e GO no [CI de #959](https://github.com/franklinbaldo/ies/actions/runs/47645844369/job/146070467856). Ensaio de 06/11: snapshot de 14 unidades na UnB e 13.671 em GO. Falta reproduzir o ciclo inteiro no anti-IES | [contrato](../contracts/cli/unidade-listar.md), [decisão](decisoes/unidade-listar.md) |
| `ies unidade pesquisar TERMO` | **INTEGRADO** (#244) | Pesquisa offline sem acento, sigla exata primeiro; coleta inicial pela lupa quando falta snapshot | [Ensaio de 06/11](validacao-live/2026-11-05-unidades-falhas-contadas.md): pesquisa após atualização com zero HTTP na UnB e em GO | [contrato](../contracts/cli/unidade-pesquisar.md), [decisão](decisoes/unidade-pesquisar.md) |
| `ies indice caminho` | **LOCAL** | Descobre o arquivo SQLite sem abrir banco ou enviar pedidos Web | Testes sintéticos no CI | [contrato](../contracts/cli/indice-caminho.md), [decisão](decisoes/indice-caminho.md) |
| `ies status` | **LOCAL**, diagnóstico Web limitado | Metadados/validação local de arquivos; GET opt-in do Controle | Não é login, certificação da sessão remota ou teste de permissões; evitar expandir flags antes das capacidades | [código](../src/status_cli.rs) |
| `ies setup` | **LOCAL** | Registra caminhos privados sem copiar credenciais | Não automatiza login, renovação ou troca de unidade; ampliar apenas se indispensável às operações já declaradas | [código](../src/configuracao.rs) |
| `ies login [--forcar]` | **PARCIAL WEB** (decisão do proprietário, 02/11/2026) | Login pela tela servida da raiz (SIP e módulo de Goiás), credenciais em arquivo `0600`, órgão exato, `hdnAcao` e botão observados, Painel pelo link do menu, gravação atômica por geração sob lock; sessão válida: 1 GET | Live PASS UnB, PEN1, PEN3, PEN4, UFRJ e GO; PEN2 bloqueada pelo ambiente (503, 403 do Cloudflare); mensagem real de credencial recusada. **Relogin único nas 9 leituras** (#200): só depois de `pagina_de_login_recebida_no_controle` ou `sessao_encerrada_rode_ies_login`, credenciais do mesmo arquivo, geração conferida sob o lock (outro processo já relogou: sem login), uma releitura do início, `relogin: true` e o login somado em `requisicoes`; escrita e prévia nunca relogam. Live PEN4 PASS com sessão desconhecida pelo servidor (9 pedidos) e geração trocada (2 pedidos); vencimento natural NOT_RUN; 302 do Controle para o login da instalação é sessão encerrada (live PEN4 PASS, 8 pedidos) ([live](validacao-live/2026-11-05-relogin.md)) | [contrato](../contracts/cli/sessao-login.md), [relogin](decisoes/sessao-login/relogin-de-leitura.md) |
| `ies esquema` | **PARCIAL LOCAL** | Lista nomes de comandos e versão | Entregar contrato/esquema útil se necessário, usando o comando existente; não criar outro inventário de comandos | [código](../src/esquema_cli.rs) |
| ~~`ies replay CENARIO`~~ | **RETIRADO** da CLI (05/11/2026) | O replay das cassettes são os testes `#[ignore]` do acervo, pelos leitores dos comandos acima; `scripts/replay` os lista e executa | Não volta à CLI; o binário de produção não liga `zip` nem `sha1` | [decisão](decisoes/acervo/replay-fora-da-cli.md) · [cassettes](cassettes.md#replay-do-acervo) |

## Próximas provas

1. **Criação de processo e lupa.** Reexecute os replays existentes. Para a
   criação, capture em uma instalação de treinamento o POST, a identidade
   criada e a releitura. Para a lupa, reproduza no anti-IES a sequência UnB capturada e
   teste a CLI atualizando o snapshot e depois pesquisando sem HTTP.
2. **Editor.** Use uma cassette por tipo de editor quando disponível. Comece
   por um documento sem assinatura e verifique versão e HTML após salvar.
   Registre a edição de documento assinado como cenário distinto.
3. **Exportação nativa.** Na UnB de treinamento, escolha um processo de teste
   com dois documentos conhecidos. Grave a oferta na árvore, o formulário,
   o POST integral, a resposta e o download. Confira os dois documentos no
   PDF. Depois, grave um ZIP seletivo e confira seu inventário.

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
          |                      |                         +-> salvar editor (#89, observar)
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

## Fila viva de implementação (referência: #56)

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

A fila é prioridade por dependência, não prova de que uma issue
esteja concluída. Só evidência de critérios e relatório
`PASS/FAIL/NOT_RUN` permitem propor fechamento ao proprietário.
O CI valida os gates e testes offline, não substitui live.

## Gate manual para PRs de capacidade

Antes de abrir uma PR, preencher na descrição:
`comando existente` → `resultado atual` → `lacuna removida` →
`evidência de efeito` → `teste comportamental` →
`requests anteriores/posteriores` → `validação por instalação`.
Se só houver nova flag, parser ou contrato sem redução demonstrável
do caminho incompleto, redirecionar o esforço para as lacunas acima.
A nova capacidade **não** fecha issue ampla enquanto os critérios
de aceitação não forem integralmente comprovados.

## Handoff #253 — retornos programados (PR Draft)

| Comando | Estado deste branch | Evidência | Lacuna |
| --- | --- | --- | --- |
| `ies unidade retornos [--mes AAAA-MM] [--json]` | **PARCIAL WEB (PR DRAFT)**: GET do Controle, link publicado de `retorno_programado_listar`, calendário por mês e tabelas com legenda conferida; recusa paginação não observada | [Contrato](../contracts/cli/unidade-listar-retornos.md), [decisão](decisoes/unidade-listar-retornos.md), [observação](como-o-sei-funciona/retorno-programado.md), testes sintéticos Rust derivados de Todos @323eb01 | Replay original PASS 14/14; live em GO e PEN3 com `--mes 2026-11` PASS (18 requisições, 0 escrita). Navegação live sem `--mes` com calendário deslocado NOT_RUN; paginação independente ainda não observada. [Relatório](validacao-replay/2026-11-05-unidade-retornos.md). Não contar como capacidade em `main` antes da integração. |
