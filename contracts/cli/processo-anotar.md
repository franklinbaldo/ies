---
type: CommandContract
title: Consultar, prever e confirmar anotação de processo na unidade
operation: processo.anotar
command: ies processo anotar NUP [--texto TEXTO | --remover] [--prioridade | --sem-prioridade] [--alterar] [--confirmar]
effect: read-or-preview-or-confirmed-write
implementation: partial
---

# Anotação de processo na unidade (#638)

Use `ies processo anotar NUP` para consultar, `--texto TEXTO` para
preparar o registro ou `--remover` para preparar a retirada. Use
`--prioridade` ou `--sem-prioridade` para marcar ou desmarcar prioridade
(`chkSinPrioridade`) e `--alterar` para atualizar o texto de uma anotação já
existente (ou altere apenas a prioridade omitindo `--texto`). Acrescente
`--confirmar` para aplicar a mudança. A escrita foi aprovada em treinamento e
está disponível em produção.
[Relatório de validação](../../docs/validacao-live/2026-11-20-promocao-7-instalacoes.md)

**BDD-ANOT-01:** dado processo aberto na unidade da sessão, com formulário de anotação publicado e anotação vazia observada, `ies processo anotar NUP --texto "T"` devolve prévia da anotação pretendida e **não executa POST**. O texto anterior só pode ser publicado se o GET do formulário `frmAnotacaoCadastro` mostrar `hdnIdProtocolo` igual ao processo e `txaDescricao` único. Texto vazio do formulário é evidência de anotação vazia; link ou formulário ausente é observação **desconhecida**, não vazia.

Entrada NUP inválido e pedido de texto vazio saem com 2 antes de ler sessão. O fluxo abre o processo, lê a unidade efetiva e sua situação `aberto_em`, segue exclusivamente o link assinado `anotacao_registrar` publicado na barra do nó `PROCESSO`, confere a identidade e lê o conteúdo do formulário. Se a unidade não tem o processo aberto, o link não foi publicado ou a tela redirecionou para login, a prévia recusa sem POST, sem inferir estado. Nunca montar URL assinada a partir do NUP nem seguir redirecionamento.

A saída JSON tem `nup`, `id_procedimento`, `unidade`, `texto` pedido, `anotacao_antes` observado, `confirmado:false`, `alterado:false`, `origem:"web"` e `requisicoes`. A saída humana avisa que nenhuma escrita ocorreu. Nenhum segredo, cookie ou hash no resultado.

## Provas independentes

- **Integração sintética:** `tests/aies_anotacao_cli.rs`, CLI real → HTTPS loopback → anti-IES → SQLite, anotação vazia persistida e zero POST; estado apenas simulado, não prova comportamento real.
- **Cassettes:** `processo-escritas-unb` (37 interações) e `processo-escritas-go` (40 interações), ambas incluem `anotacao_registrar`. Integridade verificada no GitHub Actions, mas o confronto semântico completo com a tela/ação ainda é `NOT_RUN`.
- **Treinamento/live:** `NOT_RUN`. Nenhuma requisição ao SEI foi executada por este BDD.

## Confirmação (BDD-ANOT-02)

Com `--confirmar`, a CLI abre o processo e confere a unidade ativa e a
anotação anterior no formulário original. Deriva os campos e o endereço
do formulário servido. Envia um único POST com `txaDescricao=T`, sem
seguir o redirecionamento. A confirmação exige um 302 com a ação e a
identidade esperadas e a releitura independente do formulário com
exatamente `T`. Uma falha da releitura sai com código 1 e a causa em
`ReleituraFalhou`. Se o leitor recusar o formulário relido, a CLI
propaga o erro do leitor. Uma recusa explícita gera `RecusadoPeloSei`.
Outras falhas do envio ficam em `NaoConfirmadoAposFalhaDoEnvio`.
Ambos preservam a causa do envio e indicam se o texto relido confere
ou por que a releitura falhou. O erro omite o texto da anotação.
Uma resposta inesperada sem falha tipada ou texto divergente gera
`NaoConfirmado`. Consulte o processo antes de repetir. Para sobrescrever
uma anotação não vazia com `--texto`, informe `--alterar`.

JSON de sucesso: mesmos campos da prévia mais `prioridade` e
`prioridade_antes`, agora `confirmado:true` e `alterado:true`. O SQLite
compartilhado pelo anti-IES armazena texto e prioridade e os serve na
próxima leitura. O teste vertical
`bdd_anot_02_confirma_uma_vez_e_rele_retorno_da_anotacao` e
`bdd_anot_05_prioridade_e_atualizacao_com_releitura` em
`tests/aies_anotacao_cli.rs` são sintéticos, não certificam a resposta
do SEI.

## Consulta (BDD-ANOT-03)

Sem `--texto`, `--remover`, `--prioridade` nem `--sem-prioridade`,
`ies processo anotar NUP` consulta a anotação com o formulário da barra.
Em `--json`, publica `anotacao` com o texto observado, `prioridade` (bool)
e `alterado:false`. Uma textarea explicitamente vazia no formulário do
mesmo processo produz `anotacao:null`. Formulário ausente, ilegível ou
de outra identidade produz erro.

A prova sintética `bdd_anot_03_consulta_texto_publicado_sem_post` executa os modos humano e JSON pela CLI Rust real, HTTPS loopback, anti-IES e SQLite; `bdd_anot_03_consulta_sem_anotacao_publica_null` verifica ausência observada. Os testes confirmam estado imutável, ausência de POST e orçamento observado. Comparação semântica independente com cassettes e ensaio de treinamento não estão demonstrados por esses testes.

## Retirada (BDD-ANOT-04)

`ies processo anotar NUP --remover` apresenta a prévia. Com
`--confirmar`, a CLI envia uma única submissão `anotacao_registrar`
com `txaDescricao` vazio. Confirma a retirada pelo 302 da mesma ação e
do mesmo processo e pela releitura da textarea vazia. Falha após a
tentativa termina com saída 1. Se a primeira leitura já comprovar que
a anotação está vazia, a CLI encerra com `alterado:false` e sem POST.

O anti-IES persiste a anotação vazia no SQLite efêmero.
`tests/aies_anotacao_cli.rs` cobre a CLI real via HTTPS local. Os cards
UnB e Goiás registram a ação. O relatório de treinamento acima registra
a validação para produção.

[Decisão](../../docs/decisoes/processo-anotar.md) · [Issue #638](https://github.com/franklinbaldo/ies/issues/638)
