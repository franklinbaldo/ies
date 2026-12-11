---
type: ArchitectureDecision
title: Máquinas de estado explícitas por domínio e fronteiras fail-closed
description: Substituição de estados implícitos por enums tipados, contratos de CLI alinhados e transições seguras para elevar UX, DX e AX
status: accepted
decision: explicit-domain-state-machines fail-closed-boundaries ux-dx-ax-parity
---

# 0006 — Máquinas de estado explícitas por domínio

## Problema

A auditoria em seis fatias do repositório encontrou máquinas de estado
implícitas espalhadas pela CLI, pelos fluxos de escrita e reconciliação,
pela infraestrutura de transporte/sessão e pela bancada sintética
(`iesei`/`anti-ies`). Em comum, essas máquinas codificavam transições
distintas com booleanos (`entrada_nova`, `vazio`), strings sentinela
(`"sem_trecho_editavel"`, `"D"`/`"R"`), colapso de erros para `false` ou
`Ok` (`mesma_geracao`, `atual == None` no relogin, fallback sobre sessão
encerrada) ou ausência de distinção entre falha antes do transporte,
recusa explícita de validação pelo SEI e efeito verdadeiramente incerto.

Esses estados implícitos prejudicam os três públicos ao mesmo tempo:

- **UX:** mensagens de *"efeito incerto"* ou *"Prévia da alteração"*
  aparecem quando o SEI recusou explicitamente a escrita ou quando
  nenhuma mudança era necessária.
- **DX:** invariantes ficam escondidas em combinações não checadas de
  booleanos, textos e ordens de chamada (como consultar processo
  excluído antes de conferir a sessão ou aceitar leituras repetidas após
  exceder o limite do corpo HTTP).
- **AX:** agentes automatizados recebem saídas ambíguas (`nao_comprovado`
  em upload recusado, comandos ocultos em `ies esquema`, fallbacks que
  repetem busca após sessão expirada ou recusas embrulhadas como
  `"MovimentacaoIncerta"` / `"DuplicacaoIncerta"`).

## Decisão

Adotamos **máquinas de estado explícitas locais a cada domínio** combinadas
com **fronteiras fail-closed**, preservando integralmente a
[ADR 0001](0001-rotas-por-evidencia.md) (nenhum despachante genérico
`Action`/`PageModel`) e a [ADR 0005](0005-erros-por-tipo.md) (erros
tipados na origem, propagação direta e serialização na fronteira, sem
tabelas paralelas de subcódigos):

1. **Estados algébricos no lugar de booleanos e strings sentinela.**
   Sempre que uma etapa local ou de domínio possui modos, desfechos ou
   ciclos distintos (`PedidoHttp`, `EstadoDoCorpo`,
   `FalhaNaTentativa::RecusaExplicitaDoSei`, `VisaoObservada`,
   `EstadoDoCofre`, `EstadoDaReferencia`, `Desfecho`), representamos o
   estado como `enum` em Rust junto do módulo dono da transição, exigindo
   cobertura exaustiva pelo compilador.
2. **Projeção estável na fronteira.** Contratos JSON, códigos de saída e
   chaves esperadas por humanos e agentes permanecem estáveis. Tipos
   internos projetam strings contratuais em um único ponto (`Serialize`,
   `codigo()` ou formatador humano da borda).
3. **Separação estrita entre pré-condição, recusa explícita e incerteza.**
   `tentar_submissao_via` distingue `AntesDoTransporte`,
   `RecusaExplicitaDoSei` e `AposChamarTransporte`. Uma recusa explícita
   do SEI nunca é promovida a confirmação/sucesso (corrigindo
   `propriedades_processo`, `processo_acompanhar` e
   `processo_andamento_registrar`) nem recebe embrulho enganoso de
   incerteza (`"MovimentacaoIncerta"` / `"DuplicacaoIncerta"` em
   `documento_mover` e `processo_duplicar`), preservando as observações
   de releitura exigidas por contrato em catálogos, `documento incluir`,
   `documento comentar`, `documento mover`, `processo atribuir` e
   operações em lote sem jamais confirmar o efeito.
4. **Fronteiras fail-closed sem degradação silenciosa.** Leitura de
   marcador corrompido (`.geracao`), ausência de sessão sob a trava de
   relogin, origem divergente em sessão legada, visualização
   desconhecida (`hdnTipoVisualizacao`), sessão expirada durante
   paginação continuada, rotas AJAX/editor no `anti-ies` sem sessão e
   cancelamento ou derivação sobre registros encerrados falham de forma
   explícita no primeiro ponto que detecta o fato.
5. **Paridade de descoberta para agentes e humanos.** A superfície da CLI
   alinha ajuda, saída JSON, propagação de sinalizadores globais
   (`--sem-indice`), saída de esquema (`ies esquema` incluindo flags de
   confirmação) e validação explícita de conflitos de argumentos.

## Mudanças implementadas

### 1. Superfície da CLI, UX e AX
- Padronização de erros de uso (`src/uso_invalido.rs`) e alinhamento de
  despacho/ajuda em `src/cli_despacho.rs`, `src/cli_entrada.rs`,
  `src/cli_processo.rs`, `src/cli_documento.rs`, `src/cli_marcador.rs`,
  `src/cli_unidade_tipos.rs`, `src/status_cli.rs`,
  `src/processo_prazo_cli.rs`, `src/documento_html_privado_cli.rs`,
  `src/documento_salvar_cli.rs` e `src/documento_publicacoes.rs`.
- Remoção do módulo redundante `unidade_indice_cli.rs` e exposição de
  metadados coerentes em `src/esquema_cli.rs` e `contracts/cli/esquema.md`,
  cobertos por `tests/cli_state_contract.rs`.

### 2. Escritas, prévias e reconciliação
- Inclusão de `FalhaNaTentativa::RecusaExplicitaDoSei(String)` em
  `src/formulario_web/tentativa.rs` e atualização dos fluxos de
  processo, documento, bloco, marcador e unidade para impedir promoção
  de recusa explícita do SEI a sucesso ou embrulhos enganosos de
  incerteza, mantendo as releituras de evidência onde o contrato exige.
- Separação entre prévia real, no-op (`Desfecho::JaComMesmoNome`) e
  confirmação em `src/unidade_grupos_acompanhamento/criacao.rs`.
- Classificação correta de recusa de upload em
  `src/documento_externo_incluir/confirmacao.rs` e
  `src/documento_externo_incluir_cli/confirmar.rs` (`efeito_incerto`
  impedindo `"Inclusão com efeito incerto..."` e `"nao_comprovado"`
  quando `temporario_possivel()` é falso).
- Remoção do contexto enganoso em `src/processo_duplicar.rs`
  (`enviar_duplicacao`) e preservação de `MovimentacaoRecusadaPeloSei` sem
  `"MovimentacaoIncerta"` em `src/documento_mover.rs`
  (`mapear_erro_releituras`).

### 3. Infraestrutura de transporte, sessão e estado local
- `src/transporte/cliente_https.rs`: substituição de `(&str, Option<&Envio>)`
  por `PedidoHttp<'a> { Get, Post(&'a Envio<'a>) }` em todos os
  chamadores.
- `src/transporte/resposta_http.rs`: substituição de `lido`/`vazio` por
  `EstadoDoCorpo { Vazio, Lendo { lido }, Excedido }`, tornando o excesso
  terminal sem tocar novamente o leitor subjacente.
- `src/transporte/sessao/continuidade.rs`, `src/sessao_login/fluxo.rs` e
  `src/sessao_login/gravacao.rs`: conferência incondicional de `origem`
  mesmo sem `continuidade`, falha explícita quando `atual` some sob a
  trava de relogin (`SessaoNaoConfereComMarcadorNoRelogin`) e propagação
  de `ErroMarcadorDaSessao` antes de qualquer requisição HTTP de login.
- `src/controle_contexto.rs`: substituição de `modo: Option<String>` por
  `Option<VisaoObservada>` exigindo `Detalhada | Resumida` em
  `verificavel()`.
- `src/indice_local/unidades.rs`: retorno `Ok(None)` para snapshot com
  contagem divergente sem desabilitar o SQLite da invocação.
- `src/pesquisa_web/fluxo/continuacao.rs`: propagação imediata quando
  `erro.sessao_encerrada()` ocorre na paginação por oferta, sem refazer a
  busca completa.
- `src/wizard_cli.rs`: substituição de `entrada_nova: bool` por
  `EstadoDoCofre { Preexistente, CriadaNestaTentativa }`.
- `src/documento_salvar_cli/referencias.rs`: substituição de strings
  mutáveis por `EstadoDaReferencia` mantendo serialização JSON idêntica.

### 4. Bancada `anti-ies` e estado SQLite `iesei`
- `crates/anti-ies/src/rotas.rs` e `crates/anti-ies/src/rotas/sessao.rs`:
  verificação de sessão antes da consulta de `processo_excluido` e
  fechamento de desvios em `/controlador_ajax.php`,
  `/editor/editor_processar.php`, qualquer `acao_ajax` e
  `acao=editor_salvar`.
- `crates/iesei/src/assinaturas_externas/cancelamento.rs`,
  `crates/anti-ies/src/assinaturas_externas.rs` e
  `crates/anti-ies/src/assinaturas_externas/cancelamento.rs`: proibição
  de cancelar liberações com `utilizacao` preenchida tanto na renderização
  quanto no GET do modal e no `UPDATE` SQLite.
- `crates/anti-ies/src/publicacao_documento/relacionada.rs`: exigência de
  `Situacao::Disponivel` também no `POST publicacao_gerar_relacionada`.

## Consequências e acompanhamento

- Toda nova máquina de estado em módulos de domínio ou adaptadores Web
  deve usar `enum` próprio ao invés de pares de booleanos ou strings
  livres, mantendo arquivos abaixo de 20.000 bytes (`xtask check_size`).
- **Backlog priorizado:**
  1. Estender a cobertura sintética do `anti-ies` para eventuais novas
     rotas AJAX com a mesma guarda centralizada em `rotas/sessao.rs`.
  2. Avaliar migração gradual de campos textuais restantes em recibos
     antigos para enums serializados na borda, preservando contratos JSON.
  3. Consolidar helpers de verificação pós-POST apenas onde as fontes de
     evidência forem idênticas (sem generalizar adaptadores de domínio).
