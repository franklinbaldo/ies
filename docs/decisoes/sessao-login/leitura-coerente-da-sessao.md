---
type: ImplementationDecision
title: Leitura coerente de URL e cookie da sessão, com o marcador antes e depois
operation: sessao.login
implementation: partial
status: adopted-for-scope
scope: apêndice da decisão de sessao.login (Refs #222); toda leitura dos arquivos de sessão pelos comandos que não são o ies login (ReferenciasDaSessao) lê o marcador .geracao antes e depois de URL, origem e cookie, relê os arquivos locais uma vez se o marcador mudou ou não confere com o par, e falha com sessao_trocada_durante_a_leitura se mudou de novo; o cookie lido vai com a URL até a última requisição do comando e até a colheita do índice; sessão sem marcador mantém o comportamento anterior
selected_strategy: marcador-antes-e-depois-com-uma-releitura-local
alternatives: marcador-antes-e-depois-com-uma-releitura-local,lock-compartilhado-na-leitura,cookie-relido-a-cada-requisicao,releitura-ilimitada
evidence_level: testes-sinteticos-com-intercalacao-deterministica-dos-escritores-de-producao
live_validation: not-run-so-arquivos-locais
---

# Leitura coerente da sessão

Achado da auditoria #183, aberto como
[issue #222](https://github.com/franklinbaldo/ies/issues/222). Contrato:
[gravação, geração e lock](../../../contracts/cli/sessao-login.md#gravação-geração-e-lock).

## Problema

`ReferenciasDaSessao::ler` lia a URL do Controle e a origem; o cookie
era aberto depois, por cada requisição (`cookie_privado_validado`). O
`ies login` (e o relogin da #200) e o `ies unidade trocar --confirmar`
(#205) gravam sob o lock do login, mas os leitores não o pegam. Entre as
duas leituras, um deles podia trocar os arquivos: o comando mandava a URL
da geração A com o cookie da B, e a colheita do índice relia os arquivos
por conta própria e podia registrar links sob a geração errada.

## Alternativas consideradas

- **marcador-antes-e-depois-com-uma-releitura-local (escolhida):** lê o
  marcador, a URL, a origem (conferida antes de abrir o cookie), o cookie
  e o marcador de novo. Coerente quando os dois marcadores são iguais e,
  havendo marcador, os SHA-256 dele conferem com a URL e o cookie lidos.
  O escritor renomeia por último o marcador da nova geração. Um marcador
  estável que não confere indica uma gravação em andamento ou interrompida. Incoerente: relê
  os arquivos locais uma vez (disco, nenhuma requisição). Incoerente de
  novo: `sessao_trocada_durante_a_leitura`, sem rede e sem relogin.
- **lock-compartilhado-na-leitura:** os leitores pegariam o lock do login
  em modo compartilhado. O lock é um `flock` exclusivo de
  `<url-controle>.lock`, criado por quem o pede: o leitor passaria a
  criar arquivo e a esperar até 120 s por um login alheio, e um leitor
  lento bloquearia o login. Rejeitada.
- **cookie-relido-a-cada-requisicao (situação anterior):** cada requisição
  relia o cookie; um comando de várias requisições podia mudar de geração
  no meio. Rejeitada: o cookie lido no retrato vai até a última
  requisição.
- **releitura-ilimitada:** reler até ficar coerente. Um escritor em laço
  prenderia o leitor; uma gravação interrompida, para sempre. Rejeitada.

## O que muda

- `ReferenciasDaSessao::ler(url, origem, cookie)` devolve URL, origem e
  cookie do mesmo retrato. O cookie é um `CookieDaSessao`, redigido no
  `Debug`. Nenhuma requisição dos comandos lê o arquivo do cookie: todas
  recebem o do retrato.
- A recusa da origem e a falha do cookie (ausente, permissão, sintaxe)
  ficam guardadas no `CookieDaSessao` e só aparecem onde a requisição
  pede o cookie, como antes: as recusas offline anteriores (credenciais,
  argumentos, índice) continuam vencendo, com os mesmos subcódigos. O
  arquivo do cookie nunca é aberto com a origem recusada.
- `Colheita::das_referencias` usa o mesmo retrato: o link colhido vai para
  a geração do cookie que obteve a página (antes, `Colheita::da_sessao`
  relia os arquivos por conta própria).
- `unidade trocar --confirmar` pega o lock **antes** de ler a sessão e
  regrava a URL com o cookie do retrato (antes, relia o cookie do disco).
- O `ies login` não usa o retrato: lê sob o lock que os escritores pegam.

## Leitura direta durante a troca de unidade

`unidade atual` e `status --verificar-controle-web` tentam compartilhar
`<url-controle>.lock` quando o arquivo já existe. A tentativa é imediata
e não cria arquivo. Se um escritor detém a trava, a leitura encerra
com `AtualizacaoDaSessaoEmAndamento` antes do GET.
Os leitores que conseguem compartilhar a trava mantêm o retrato protegido
durante o GET e a coleta de ofertas. A trava é liberada antes de publicar
a saída ou de tentar renovar uma sessão vencida.

A conferência por marcador continua obrigatória. Uma leitura iniciada
antes de existir o arquivo de trava usa o caminho anterior. A coordenação
é local ao perfil. Consulte a [prova da troca concorrente](../../../tests/aies_unidade_cli/troca_e_abertura_concorrente.rs).

## Concorrência no Controle

`unidade recebidos`, `unidade gerados`, `unidade listar-processos`,
`unidade colunas` com ou sem `--definir` e `marcador listar-processos`
pedem acesso exclusivo quando o arquivo de trava da sessão já existe.
A trava protege toda a sequência entre a leitura da tela e a última
página, releitura ou restauração do filtro. Essas consultas podem
mudar visão, página ou filtro durante a operação.

Se outro comando detém a trava, a operação sai com código 1 e
`ControleEmUsoPorOutroComando` antes de fazer pedidos. Aguarde o outro
comando e repita a consulta. A trava fica livre antes da tentativa
de relogin. Cada tentativa adquire sua própria trava. Sessões sem
arquivo de trava continuam pelo retrato local.

## Lacuna: sessão sem marcador

Sessão preparada fora do `ies login` (três arquivos escritos à mão, sem
`<url-controle>.geracao`) não tem geração para comparar: a leitura é a de
antes, sem releitura, e a mistura continua possível se alguém regravar à
mão no meio. Na primeira gravação pelo IES, o escritor instala um
marcador inicial antes de trocar o cookie ou a URL. Se houver um par
legível, o marcador inicial descreve esse par. Durante a troca, uma
leitura que misture arquivos falha na conferência. Por último, o escritor
publica o marcador da nova geração.

## Verificação

Testes em `src/sessao_login/tests_snapshot.rs`, com os escritores de
produção (`gravacao::gravar` e `regravar_url_do_controle`) chamados entre
a URL e o cookie por um gancho determinístico: relogin uma vez (relê,
geração B inteira), troca de unidade uma vez (relê, URL nova), troca nas
duas leituras (falha tipada, `sessao_encerrada` não dispara relogin),
gravação interrompida (falha tipada), sem marcador (lacuna) e origem
divergente (cookie nunca aberto). O teste de primeira publicação em
`src/sessao_login/gravacao.rs` confere o par anterior, a recusa do par
misto e o par da nova geração. A colheita grava sob a geração A mesmo
com B gravada antes de colher. Em `src/processo_obter/tests_sessao.rs`,
um relogin concorrente no meio de `processo NUP` não muda o cookie das
requisições seguintes. Nada novo vai ao SEI; não há ensaio live (só
arquivos locais).

## Revisitar quando

- a gravação deixar de publicar o marcador da nova geração por último;
- surgir leitor de sessão que não passe por `ReferenciasDaSessao`.
