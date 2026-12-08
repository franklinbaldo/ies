---
type: Guide
title: Evidências da expansão de capacidades
description: Replays e testes documentados após a linha de base da matriz
---

# Evidências da expansão de capacidades

Parte da [matriz de capacidades](matriz-derivacao-cli.md).

## Melhorias reaproveitadas do Todos

- A leitura de pastas com processo anexado confere o vínculo com a árvore
  aberta e preserva a conferência das identidades documentais. A suíte Rust
  cobriu uma pasta mista, protocolo na posição errada e vínculo com outro
  processo. Ensaio novo no SEI de treinamento em IES: `NOT_RUN`.
  [Observação no Todos](https://github.com/franklinbaldo/todos/pull/1296) ·
  [IES #1233](https://github.com/franklinbaldo/ies/pull/1233) ·
  [CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47988416046)
- `--frase-exata` põe entre aspas o texto da busca de documentos ou de
  processos com `--considerar-documentos`. A CLI e o anti-IES verificaram
  o campo `q` no POST inicial e no da segunda página. Ensaio em
  treinamento: `NOT_RUN`. [IES #1234](https://github.com/franklinbaldo/ies/pull/1234) ·
  [CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47988652331)
- A caixa detalhada lê todas as páginas com `--todas`. Use
  `--restaurar-visao` para voltar à resumida após a leitura quando a sessão
  começou nela. Cobertura e restauração passaram em testes sintéticos.
  Ensaio novo em treinamento: `NOT_RUN`.
  [IES #1235](https://github.com/franklinbaldo/ies/pull/1235) ·
  [CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47989196634)
- A caixa, o detalhe do bloco e a consulta individual publicam URLs de
  navegação quando o índice tem registro de aceite da forma correspondente.
  Os testes cobriram as duas formas de entrada, a origem e a releitura
  dos ids do detalhe do bloco. [IES #1236](https://github.com/franklinbaldo/ies/pull/1236) ·
  [CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47990545701)
- `documento salvar --vincular-referencias` consulta números SEI e NUP na
  prévia e, com `--confirmar`, grava as âncoras e as confere na releitura.
  A CLI e o anti-IES cobriram um documento, um processo e uma referência
  sem alvo confirmado, que permaneceu como texto. Novo ensaio em
  treinamento: `NOT_RUN`. [IES #1237](https://github.com/franklinbaldo/ies/pull/1237) ·
  [CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47991348698)
- Na leitura histórica, o IES já combina `--versao N` e `--saida` e aceita
  `id_documento` duplicado com valores idênticos. A inspeção das listas
  de versões gravadas nas sete instalações encontrou 14 links históricos,
  cada um com uma ocorrência de `versao`. As cassettes foram verificadas
  pelos hashes dos ZIPs e membros. A regra do parâmetro segue a forma
  observada. [Contrato](../contracts/cli/documento-obter-versoes.md) ·
  [Goiás](../cassettes/go/liberacoes-e-versoes-leitura-go--3ca10f1df295.md) ·
  [PEN1](../cassettes/pen1/liberacoes-e-versoes-leitura-pen1--f46eada4effb.md)

## Evidências por capacidade

- [Publicações de documento](matriz-derivacao-cli-documento.md#publicações-de-um-documento)
- [Busca de assunto](../contracts/cli/assunto-buscar.md)
- [Busca de contato](../contracts/cli/contato-buscar.md)
- [Grupos de blocos](matriz-derivacao-cli-unidade.md#grupos-de-blocos-da-unidade)
- [Lixeira](matriz-derivacao-cli-unidade.md#lixeira-da-unidade)
- [Sobrestados](matriz-derivacao-cli-unidade.md#processos-sobrestados-da-unidade)
- [Prazos](matriz-derivacao-cli-unidade.md#controles-de-prazo-da-unidade)
- [Assinaturas externas](matriz-derivacao-cli-documento.md#histórico-de-assinaturas-externas)
- [Textos padrão](matriz-derivacao-cli-unidade.md#textos-padrão-da-unidade)
- [Comentários de documento](matriz-derivacao-cli-documento.md#comentários-de-um-documento)
- [Grupos de contatos](matriz-derivacao-cli-unidade.md#grupos-de-contatos-da-unidade)
- [Grupos de e-mail](matriz-derivacao-cli-unidade.md#grupos-de-e-mail-da-unidade)
- [Detalhe do grupo de e-mail](matriz-derivacao-cli-unidade.md#consultar-grupo-de-e-mail)
- [Movimentação de documentos](matriz-derivacao-cli-documento.md#movimentação-entre-processos)
- [Consulta de texto padrão](matriz-derivacao-cli-unidade.md#consultar-texto-padrão-da-unidade)
- [Consulta de grupo de contatos](matriz-derivacao-cli-unidade.md#consultar-grupo-de-contatos)
- [Pesquisas salvas](matriz-derivacao-cli-usuario.md#pesquisas-salvas-do-usuário)
- [Anotação de documento em bloco](matriz-derivacao-cli-bloco.md#anotar-documento-no-bloco)
- [Criação de texto padrão](matriz-derivacao-cli-unidade.md#criar-texto-padrão-da-unidade)
- [Unidades permitidas](matriz-derivacao-cli-usuario.md#unidades-permitidas-ao-usuário)
- [Grupos de acompanhamento](matriz-derivacao-cli-unidade.md#grupos-de-acompanhamento-especial)
- [Histórico de acessos](matriz-derivacao-cli-usuario.md#histórico-de-acessos-do-usuário)
- [Alteração de texto padrão](matriz-derivacao-cli-unidade.md#alterar-texto-padrão-da-unidade)
- [Consulta de destinos](matriz-derivacao-cli-unidade.md#consultar-destinos-na-lupa)
- [Pontos de controle](matriz-derivacao-cli-processo-controle.md#pontos-de-controle-do-processo)
- [Exclusão de texto padrão](matriz-derivacao-cli-unidade.md#excluir-texto-padrão-da-unidade)
- [Acompanhamentos especiais](matriz-derivacao-cli-unidade.md#listar-acompanhamentos-especiais)
- [Acessos externos do processo](matriz-derivacao-cli-processo-controle.md#acessos-externos-do-processo)
- `bloco.retirar` na UnB. [PR #1116](https://github.com/franklinbaldo/ies/pull/1116) · [Replay](https://github.com/franklinbaldo/ies/actions/runs/47856872840) · [Suíte Rust](https://github.com/franklinbaldo/ies/actions/runs/47856887516)
- `grupo_email.criar` no PEN3. [PR #1133](https://github.com/franklinbaldo/ies/pull/1133) · [Replay](https://github.com/franklinbaldo/ies/actions/runs/47859489548) · [Suíte Rust](https://github.com/franklinbaldo/ies/actions/runs/47858429382)
- `processo.cancelar_acesso_externo` em Goiás. [PR #1137](https://github.com/franklinbaldo/ies/pull/1137) · [Replay](https://github.com/franklinbaldo/ies/actions/runs/47858393262) · [Suíte Rust](https://github.com/franklinbaldo/ies/actions/runs/47858395750)
- `grupo_acompanhamento.criar` no PEN1, em Goiás, na UFRJ e na UnB. [PR #1134](https://github.com/franklinbaldo/ies/pull/1134) · [Replay](https://github.com/franklinbaldo/ies/actions/runs/47858329952) · [Suíte Rust](https://github.com/franklinbaldo/ies/actions/runs/47858345381)
- `processo.ponto_de_controle` na UFRJ. [PR #1141](https://github.com/franklinbaldo/ies/pull/1141) · [Replay](https://github.com/franklinbaldo/ies/actions/runs/47861385007) · [Suíte Rust](https://github.com/franklinbaldo/ies/actions/runs/47861399950)
- `grupo_email.alterar` no PEN3. [PR #1143](https://github.com/franklinbaldo/ies/pull/1143) · [Replay](https://github.com/franklinbaldo/ies/actions/runs/47861661244) · [Suíte Rust](https://github.com/franklinbaldo/ies/actions/runs/47861670238)
- `grupo_acompanhamento.alterar` no PEN1, em Goiás, na UFRJ e na UnB. [PR #1146](https://github.com/franklinbaldo/ies/pull/1146) · [Replay](https://github.com/franklinbaldo/ies/actions/runs/47862448752) · [Suíte Rust](https://github.com/franklinbaldo/ies/actions/runs/47862456115)
- `documento.comentar` em Goiás. [PR #1147](https://github.com/franklinbaldo/ies/pull/1147) · [Replay](https://github.com/franklinbaldo/ies/actions/runs/47864812942) · [Suíte Rust](https://github.com/franklinbaldo/ies/actions/runs/47864831272)
- `grupo_bloco.criar` na UnB, em Goiás e na UFRJ. [PR #1145](https://github.com/franklinbaldo/ies/pull/1145) · [Replay](https://github.com/franklinbaldo/ies/actions/runs/47864734407) · [Suíte Rust](https://github.com/franklinbaldo/ies/actions/runs/47864700753)
- `grupo_email.excluir` no PEN3. [PR #1152](https://github.com/franklinbaldo/ies/pull/1152) · [Replay](https://github.com/franklinbaldo/ies/actions/runs/47866480781) · [Suíte Rust](https://github.com/franklinbaldo/ies/actions/runs/47866480401)
- `grupo_acompanhamento.excluir` no PEN1, em Goiás, na UFRJ e na UnB. [PR #1155](https://github.com/franklinbaldo/ies/pull/1155) · [Replay](https://github.com/franklinbaldo/ies/actions/runs/47867641991) · [Suíte Rust](https://github.com/franklinbaldo/ies/actions/runs/47867666613)
- `grupo_bloco.alterar` na UnB, em Goiás e na UFRJ. [PR #1157](https://github.com/franklinbaldo/ies/pull/1157) · [Replay](https://github.com/franklinbaldo/ies/actions/runs/47868252672) · [Suíte Rust](https://github.com/franklinbaldo/ies/actions/runs/47868258383)
- `cadastro.listar` para tipos de processo em Goiás. [PR #1153](https://github.com/franklinbaldo/ies/pull/1153) · [Replay](https://github.com/franklinbaldo/ies/actions/runs/47867487120) · [Suíte Rust](https://github.com/franklinbaldo/ies/actions/runs/47867507619)
- **#1127**. Duplicação seletiva de processo com releitura. [Replay PEN1](https://github.com/franklinbaldo/ies/actions/runs/47873709163) · [CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47873723584).
- **#1163**. Excluir um grupo de blocos e verificar o catálogo. [Replay UnB, Goiás e UFRJ](https://github.com/franklinbaldo/ies/actions/runs/47875440721) · [CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47875454391).
- **#1160**. Painel de Controle da unidade. [Replay em sete instalações](https://github.com/franklinbaldo/ies/actions/runs/47877550142) · [CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47877567367).
- **#1166**. Alteração da descrição de documento interno com releitura. [Replay Goiás](https://github.com/franklinbaldo/ies/actions/runs/47883075427) · [CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47883094068).
- **#1162**. Desempenho dos processos por período e modo. [Replay PEN1, Goiás e UnB](https://github.com/franklinbaldo/ies/actions/runs/47887045855) · [CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47887058106).
- `unidade.estatisticas` [PR #1181](https://github.com/franklinbaldo/ies/pull/1181) · [replay](https://github.com/franklinbaldo/ies/actions/runs/47890212538) · [CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47890219074)
- `documento.enviar_email` [PR #1178](https://github.com/franklinbaldo/ies/pull/1178) · [replay PEN1](https://github.com/franklinbaldo/ies/actions/runs/47890508305) · [CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47890521034)
- `processo.enviar_email` [PR #1186](https://github.com/franklinbaldo/ies/pull/1186) · [replay PEN1 e Goiás](https://github.com/franklinbaldo/ies/actions/runs/47893126085) · [CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47893133094)
- `grupo_contato.excluir` [PR #1184](https://github.com/franklinbaldo/ies/pull/1184) · [replay](https://github.com/franklinbaldo/ies/actions/runs/47894031889) · [CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47894025842)
- `documento.cancelar_publicacao` [CLI #1175](https://github.com/franklinbaldo/ies/pull/1175) · [bancada #1191](https://github.com/franklinbaldo/ies/pull/1191) · [replay UnB](https://github.com/franklinbaldo/ies/actions/runs/47896612909)
- `grupo_contato.criar` [PR #1192](https://github.com/franklinbaldo/ies/pull/1192) · [replay](https://github.com/franklinbaldo/ies/actions/runs/47899371850) · [CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47899148922)
- `processo.excluir` [PR #1195](https://github.com/franklinbaldo/ies/pull/1195) · [replay PEN1](https://github.com/franklinbaldo/ies/actions/runs/47897084702) · [bancada](https://github.com/franklinbaldo/ies/actions/runs/47897078578/job/146902469293)
- `documento.agendar_publicacao` [CLI #1187](https://github.com/franklinbaldo/ies/pull/1187) · [bancada #1203](https://github.com/franklinbaldo/ies/pull/1203) · [replay UnB](https://github.com/franklinbaldo/ies/actions/runs/47900763909)
- `processo.juntar` [PR #1201](https://github.com/franklinbaldo/ies/pull/1201) · [replay UnB](https://github.com/franklinbaldo/ies/actions/runs/47902698824) · [CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47904829523/job/146926606160)
- `documento.excluir` [PR #1197](https://github.com/franklinbaldo/ies/pull/1197) · [replay UnB](https://github.com/franklinbaldo/ies/actions/runs/47902642896) · [CI Rust](https://github.com/franklinbaldo/ies/actions/runs/47905117346/job/146927538418)
- `processo.liberar_acesso_externo` [PR #1205](https://github.com/franklinbaldo/ies/pull/1205) · [replay PEN1](https://github.com/franklinbaldo/ies/actions/runs/47908112329) · [suíte da CLI contra o anti-IES](https://github.com/franklinbaldo/ies/actions/runs/47907072500/job/146934331507)
- `documento.liberar_assinatura_externa` [PR #1213](https://github.com/franklinbaldo/ies/pull/1213) · [replay UFRJ](https://github.com/franklinbaldo/ies/actions/runs/47909321956) · [suíte da CLI contra o anti-IES](https://github.com/franklinbaldo/ies/actions/runs/47909681116)
- `documento.cancelar_assinatura_externa` [PR #1215](https://github.com/franklinbaldo/ies/pull/1215) · [replay UFRJ](https://github.com/franklinbaldo/ies/actions/runs/47910667743) · [suíte da CLI contra o anti-IES](https://github.com/franklinbaldo/ies/actions/runs/47909681116)
- `documento.incluir` [PR #1193](https://github.com/franklinbaldo/ies/pull/1193) · [replay Goiás e UnB](https://github.com/franklinbaldo/ies/actions/runs/47910610213) · [suíte da CLI contra o anti-IES](https://github.com/franklinbaldo/ies/actions/runs/47910680443)
- `grupo_contato.alterar` [PR #1217](https://github.com/franklinbaldo/ies/pull/1217) · [replay](https://github.com/franklinbaldo/ies/actions/runs/47911013858) · [suíte da CLI e SQLite](https://github.com/franklinbaldo/ies/actions/runs/47908453944)
- `documento.criar_relacionada` [PR #1216](https://github.com/franklinbaldo/ies/pull/1216) · [replay UnB](https://github.com/franklinbaldo/ies/actions/runs/47911481671) · [testes da CLI e SQLite](https://github.com/franklinbaldo/ies/actions/runs/47911575320)
- `documento.listar_versoes` [PR #1221](https://github.com/franklinbaldo/ies/pull/1221) · [replay UnB e UFRJ](https://github.com/franklinbaldo/ies/actions/runs/47914839092) · [suíte da CLI](https://github.com/franklinbaldo/ies/actions/runs/47914853592)
