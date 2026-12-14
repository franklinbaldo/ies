---
type: CommandContract
title: Incluir documento ou processo em bloco pela interface Web
description: Contrato público unificado de bloco.incluir, com duas transições distintas e confirmação verificável
operation: bloco.incluir
command: ies bloco incluir BLOCO --processo NUP|--documento DOC [--documento DOC ...] [--disponibilizar] [--confirmar]
effect: write
implementation: stub
---

# `ies bloco incluir BLOCO --processo NUP | --documento DOC [--documento DOC ...] [--disponibilizar] [--confirmar]`

**Contrato aprovado de gramática:** decisão do proprietário registrada em
[#381](https://github.com/franklinbaldo/ies/issues/381#issuecomment-6746036266),
consolidando a inclusão de documento em bloco de assinatura (#381) e de
processo em bloco interno/de reunião (#343). Tanto a família documental
quanto a processual oferecem prévia, confirmação idempotente e inclusão
em produção e bancada sintética (após validação live em 12/12/2026).
Conservar a CLI exclusivamente Web, sem REST/SOAP, nem URL/hashes adivinhados.

## Entrada e resolução de identidade

- `BLOCO`: número decimal positivo publicado pela lista da unidade.
- Escolher **exatamente uma** forma de alvo: `--documento DOC` (um ou mais números SEI opacos, todos do mesmo processo)
  ou `--processo NUP` (identidade processual opaca). `--disponibilizar` exige `--documento`
  (usa o botão `sbmIncluirDisponibilizar` de `frmBlocoEscolher` para incluir e disponibilizar em um único POST).
  Ausência dos dois alvos, mistura dos dois, `--processo` com `--disponibilizar` ou número de bloco inválido: erro de uso (saída 2), antes da sessão ou rede. `--json` e `--unidade` continuam globais.
  Repetições do mesmo `--documento` no pedido ou documentos de processos distintos falham fechados antes do POST.
- **Documento:** `BLOCO` precisa designar inequivocamente um bloco de
  **assinatura** e `DOC` precisa resolver-se a um único documento e processo
  acessíveis, pelo mesmo índice/pesquisa/árvore usados por
  [`ies documento DOC`](documento-obter.md). A barra só autoriza seguir
  o link da identidade documental efetivamente observada. Ambiguidade de
  DOC entre processos, ausência de vínculo DOC↔NUP ou barra sem ação:
  recusar com a causa tipada, **nunca escolher o primeiro resultado**.
  Este comando não recebe um NUP oculto nem fabrica o vínculo.
- **Processo:** `BLOCO` precisa ser encontrado em **exatamente um** tipo
  apropriado entre **interno** e **reunião**, consultando as listas tipadas
  publicadas pela unidade ([`ies bloco listar --tipo`](bloco-listar.md)).
  Se ambos os tipos oferecerem o mesmo número sem desambiguação observável,
  recusar sem escrita. O NUP textual exato no detalhe tipado do bloco
  comprova o pertencimento; nesse caso não abrir a árvore nem consultar a
  oferta ou a lupa, e não inferir acessibilidade fora do bloco. Se o alvo
  estiver comprovadamente ausente, a prévia exige abertura independente e
  confronto do NUP.
  Bloco de assinatura não aceita `--processo`; interno/reunião não
  aceita `--documento`. Não inventar a categoria do bloco pelo número.
- O número de bloco não encontrado na **página observada** é
  `não encontrado nesta página`, não prova de inexistência global.
  Sem link único e contexto completo, a CLI recusa antes de escrever.

## Prévia e idempotência

Sem `--confirmar`, a CLI lê bloco, identidade do alvo e pertencimento
antes da operação; quando há inclusão a prever, confere a ação oferecida.
Informa `tipo_bloco`,
`alvo`, `presente_antes` e a necessidade de inclusão, sem gravar.
O item já comprovadamente presente tem resultado idempotente
`alterado:false`, mesmo com `--confirmar`, sem POST/GET mutador de
negócio. Para processo já presente, a leitura do detalhe basta; a
revalidação de sessão não equivale a escrita processual.
Quando o detalhe do bloco não é completo e não contém o alvo, o pertencimento
não é verificável: a prévia e a confirmação falham com
`DetalheIncompletoSemDocumento` (documento) ou
`PertencimentoNaoComprovado` (processo), saída 1, sem escrita. Ausência
não é afirmada a partir de lista parcial.

A leitura `ies bloco N` é ampliada na mesma fatia de prévia
processual para resolver detalhes de **assinatura, interno e reunião**
pelas listas tipadas publicadas ([contrato](bloco-obter.md)).
O número do bloco é sequência única da instalação (observado na UnB em
20/11/2026: 2503 assinatura, 2502 interno); encontrado numa lista tipada,
não se exige ler as páginas restantes das outras. Achado em duas listas
continua sendo identidade ambígua.
A ampliação tem comprovação sintética, não prova de paridade com
instalação real. Não usar HTML inventado como evidência externa.

## Confirmação e prova causal

Com `--confirmar`, quando houver inclusão a realizar, conferir novamente
o alvo, o tipo, a oferta da ação e os controles da tela fresca; derivar a
submissão estritamente do formulário servido, preservando ocultos recebidos e recusando campos
editáveis não observados. Efetuar **uma** escrita oferecida e **nenhum
retry**. Não seguir redirecionamentos automaticamente. A aceitação HTTP
sem releitura não certifica a inclusão.

As duas transições Web são distintas e não devem ser modeladas por um
POST genérico:

- **Documento → assinatura:** o oráculo Todos usa a ação
  `bloco_escolher`, controles de documentos e seleção do bloco. A
  confirmação candidata é 302 com destino da própria ação, seguida de
  **releitura independente** do detalhe de assinatura, conferindo
  documento pela identidade durável, não apenas número ou posição.
- **Processo → interno/reunião:** o oráculo Todos usa o formulário do
  processo (`frmVisualizar`), campos de bloco e ocultos frescos. A
  confirmação candidata é 302 para a árvore, seguida de releitura do
  **detalhe tipado do bloco** que contenha o NUP exato. A associação
  processo↔bloco deve persistir nas consultas seguintes.

Essas formas são **hipóteses derivadas do Todos**, não transcrições
certificadas dos corpos originais das cassettes. A fatia começa pelos
cards e pelo confronto apropriados; se a transição não estiver gravada,
usar hipótese/fixture mínima e RED/GREEN, sem cassette-gate.

## Saída e erros

Sucesso ou prévia (saída 0) publicam somente dados observáveis,
sem URLs assinadas, senhas, cookies ou `infra_hash`:

```json
{"bloco": "12", "tipo_bloco": "assinatura",
 "alvo": {"documento": "0011505"},
 "confirmado": false, "alterado": false,
 "presente_antes": false, "presente_depois": false}
```

Para processo, `alvo` traz `{"processo": "NUP"}`. Todos os campos
booleanos têm sempre valor; não há `null`. Sem escrita, `presente_depois`
repete o pertencimento lido antes. Com inclusão comprovada, `confirmado:true`,
`alterado:true`, `presente_depois:true` (releitura independente).
Quando mais de um `--documento` é informado, `alvo` traz `{"documentos": [...]}`
e a resposta inclui `documentos` (com `documento`, `presente_antes` e `presente_depois` por item),
mantendo o mesmo esquema na inclusão unitária sem `--disponibilizar`.
Com `--disponibilizar`, a resposta traz ainda `disponibilizar: true`,
`disponibilizado_antes` e `disponibilizado_depois`, e a confirmação exige
que o bloco esteja `Disponibilizado` na releitura independente.
Se já presente (e, com `--disponibilizar`, já disponibilizado), `alterado:false` e nenhuma nova escrita. `confirmado`
representa a solicitação do usuário; não é prova autônoma de efeito.
Na prévia documental de alvo ausente, apresentar que a confirmação é
necessária. Para processo ausente, a confirmação nova é exclusivamente sintética;
para alvo já presente, não há inclusão a confirmar.

Causas observáveis são erros tipados preservados até a
fronteira (ADR 0005), sem catálogo/subcódigo novo: alvo ambiguamente
identificado, bloco de tipo inadequado, item já presente, ação ou
formulário não oferecido, recusa da instalação, leitura insuficiente
(`DetalheIncompletoSemDocumento`) e processo sem pertencimento comprovado.
Falha antes da escrita: saída 1, sem mutação. Após tentativa de
escrita sem prova suficiente: **saída 1** com um erro tipado de
efeito incerto (a confirmação documental corresponde ao BDD-381-02),
carregando o que foi observado e orientando nova consulta de leitura,
**nunca retry** (decisão [#681](https://github.com/franklinbaldo/ies/issues/681)).
Se a leitura posterior divergir, não afirmar sucesso por mera coincidência
do estado desejado sem aceitação causal da submissão.
Se o POST documental receber `ValidacaoRecusadaPeloSei`, manter a recusa
como causa do erro mesmo que a releitura independente encontre o documento
no bloco; esse estado pode resultar de uma inclusão concorrente. A releitura
é diagnóstica, não converte a tentativa recusada em sucesso. Se ela também
falhar, preservar no erro tanto a validação recusada quanto a falha observada;
em qualquer caso, não repetir o POST.

## Critérios de implementação e provas

Fatiar por alvo, sem abrir duas PRs concorrentes para o mesmo estado:
primeiro `--documento` em assinatura, depois `--processo` em
interno/reunião, com um único contrato. Cada fatia contém CLI real,
anti-IES funcional com SQLite efêmero, prévia, confirmação e leitura
posterior em nova execução da CLI. O estado pertence ao banco, não a
HTML congelado. Registrar **separadamente**: (1) PASS/FAIL/NOT_RUN
sintético CLI↔anti-IES↔SQLite, (2) confronto independente de ambos
com cassettes originais, (3) live em treinamento autorizado. Ausência
de cassette/REA/live não impede implementar/integrar código sintético
com CI oficial verde.

**Orçamento de requisições:** declarar e testar por caminho realmente
publicado, sem fixar número fictício antes do primeiro E2E. Prévia não
envia POST mutador; confirmação envia no máximo uma mutação e uma
verificação independente. O GET de abrir processo pode ter efeito e
precisa de avaliação anterior ao ensaio live.

**Evidências de origem:** [bloco.incluir](../evidencias/bloco-incluir.md);
[cards UnB](../../cassettes/unb/bloco-incluir-anotar-retirar-unb--c3232a87e814.md)
e [PEN1 interno](../../cassettes/pen1/bloco-interno-processos-pen1--69795bb274d6.md);
[guia cassette-first](../../docs/anti-ies/ciclo-cassettes.md).
A existência dos cards não demonstra que as transições nem seus corpos
tenham sido capturados.

No PEN1, a captura de bloco interno registra a seleção oferecida pela
árvore, o POST `rel_bloco_protocolo_cadastrar` e o 302 para a árvore.
O detalhe do mesmo bloco passa de vazio a uma linha com o NUP.
O replay do leitor verifica esses dois estados do detalhe. O corpo
da requisição POST não faz parte da captura. Os 302 históricos de inclusão
processual são observações contabilizadas separadamente no gate do acervo,
não aceites certificados pelo predicado sintético. O contrato permanece
`stub` no agregado; a escrita processual não tem paridade externa comprovada.

## Produção (20/11/2026)

A escrita `bloco incluir --documento` foi promovida no ensaio de treinamento
([relatório](../../docs/validacao-live/2026-11-20-promocao-7-instalacoes.md)):
seis PASS e um NOT_RUN (PEN4 sem bloco de assinatura). Em 14/12/2026, o lote
multi-`--documento` (`pen1..4`, `go`, `ufrj`) e `--disponibilizar` (`ufrj`, via
`sbmIncluirDisponibilizar`) também foram validados ao vivo e seguem habilitados
em produção ([relatório 14/12](../../docs/validacao-live/2026-12-14-avanco-cadastro-e-blocos.md)).
A confirmação documental grava também em produção; esta promoção não se estende a
`--processo`. A confirmação processual de alvo presente é somente um
no-op; a inclusão de alvo ausente permanece indisponível em produção e
nas instalações públicas de treinamento. Prévia, POST
único, releitura e ausência de retry continuam obrigatórios para a escrita.
