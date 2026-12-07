---
type: Guide
title: Matriz de derivação dos comandos ies unidade
description: Linhas da matriz de derivação para listar-processos, colunas, recebidos, gerados, atual e trocar, com as decisões e pendências da caixa da unidade
---

# Matriz de derivação — `ies unidade *`

Parte da [matriz de capacidades](matriz-derivacao-cli.md), com evidências
da caixa, da troca de unidade e de retornos programados. A matriz geral
mantém a [listagem e a pesquisa pela lupa](matriz-derivacao-cli.md#capacidades-por-comando).

| Comando existente | Estado na main | Comportamento | Evidência e pendências | Referência |
| --- | --- | --- | --- | --- |
| `ies unidade listar-processos [--pagina N]` | **PARCIAL WEB** (decisão do proprietário, 02/11/2026) | Visão D com colunas, categoria observada na R do mesmo GET e `colunas_ausentes`; troca R→D sem volta ou D direta, sem restaurar visão nem página (a sessão fica na D); 1 GET + 0 a 2 POST, 1 GET em regime estável | [live 04/11](validacao-live/2026-11-04-unidade-paginacao.md): PASS UnB, PEN1, PEN3, PEN4 (D com 3 páginas), UFRJ (D de 1 página, após correção); GO 5.0.3 PASS na [3ª tentativa](validacao-live/2026-11-04-unidade-paginacao-go-pen2.md) (página de 10, R→D, D lembrada, D→R; sem 403 a 90 s); PEN2 NOT_RUN ([2ª tentativa](validacao-live/2026-11-04-unidade-paginacao-go-pen2.md): login com 403 do Cloudflare na PEN2 e interrompido pelo proxy em GO); [replay](validacao-replay/2026-11-04-unidade-listar-processos-acervo.md) | [contrato](../contracts/cli/unidade-listar-processos-visao-detalhada.md) |
| `ies unidade colunas [--definir todas\|LISTA [--confirmar]]` | **PARCIAL WEB** (`--definir`: escrita remota) | 12 opções do catálogo do Nível de detalhe com `disponivel` (a UnB 4.0.9 publica 11) e `marcada`; D: 2 GET; R: 2 GET + 1 POST D, e a sessão fica na D. `--definir`: prévia sem salvar; `--confirmar`: 1 POST de salvar + 1 GET de verificação, reconciliação e saída 1; resposta do salvar esperada só com o sinal de gravação (`inicializar` `'1'=='1'`) | Live PASS PEN1 e UnB 02/11, UnB 04/11; PEN1 04/11 FAIL (saída 1, sem efeito, causa não registrada: [análise](validacao-live/2026-11-04-definir-colunas-pen1.md)); PEN4 04/11 **PASS** (3 → 12 colunas, 1 POST com sinal de gravação, sem reconciliação, `colunas_ausentes` vazia: [relatório](validacao-live/2026-11-04-definir-colunas-pen4.md)); PEN3 5.0.4 **PASS** (12 colunas, 1 POST, sem reconciliação: [relatório](validacao-live/2026-11-04-definir-colunas-pen3.md)) | [leitura](../contracts/cli/unidade-colunas.md), [escrita](../contracts/cli/unidade-definir-colunas.md) |
| `ies unidade recebidos [--pagina N]` | **PARCIAL WEB** (decisão do proprietário, 02/11/2026) | Lista Recebidos: página observada com total e faixa; `--pagina N` com 1 GET + até 1 POST; sessão na D: troca para R e fica nela (+1 POST) | [live 04/11](validacao-live/2026-11-04-unidade-paginacao.md): PASS UnB, PEN1, PEN3, PEN4, UFRJ (página lembrada); GO 5.0.3 PASS na [3ª tentativa](validacao-live/2026-11-04-unidade-paginacao-go-pen2.md) (página de 10, R→D, D lembrada, D→R; sem 403 a 90 s); PEN2 NOT_RUN ([2ª tentativa](validacao-live/2026-11-04-unidade-paginacao-go-pen2.md)); lista vazia sem tabela de GO lida no replay; [replay](validacao-replay/2026-11-04-unidade-listar-processos-acervo.md) | [contrato](../contracts/cli/unidade-recebidos-gerados.md) |
| `ies unidade gerados [--pagina N]` | **PARCIAL WEB** (idem) | Lista Gerados, mesma regra e mesmo transporte | Idem | [contrato](../contracts/cli/unidade-recebidos-gerados.md) |
| `ies unidade atual` | **PARCIAL WEB** | Rótulo da unidade na página de Controle identificável | Live PASS UnB, UFRJ, PEN1, PEN3, PEN4 e GO (2ª execução) em [02/11](validacao-live/2026-11-02-leitura-controle.md); PEN2 NOT_RUN (503). Não infere permissão nem troca unidade | [contrato](../contracts/cli/unidade-atual.md) |
| `ies unidade trocar SIGLA [--confirmar]` | **PARCIAL WEB** (#205, escrita de estado da sessão) | Prévia pela tela `infra_trocar_unidade` do `lnkInfraUnidade` do Controle (2 req.; já na unidade, 1); `--confirmar`: lock do login, 1 POST com `selInfraUnidades`, os dois 302 (`http://` no GO, hash de 192) até o Controle novo (5 req.), URL da sessão e marcador regravados, links assinados da instalação apagados do índice; desvio depois do POST sai com 1 | Live **PASS** UFRJ 4.1.5 05/11 (PR-P → PR-A → PR-P, 2/5/5 req. iguais aos túneis, resíduo do #173 limpo: [relatório](validacao-live/2026-11-05-unidade-trocar.md)); UnB, GO e PEN NOT_RUN; [replay](validacao-replay/2026-11-05-unidade-trocar-acervo.md); PEN sem gravação de troca | [contrato](../contracts/cli/unidade-trocar.md), [decisão](decisoes/unidade-trocar.md) |
| `ies unidade acervo --em DATA [--saida ARQUIVO]` | **PARCIAL WEB** | Leitura histórica integrada (#895/#906), replay em sete instalações; exportação local JSON integral, inclusive zero explícito sintético, após conferência de cobertura, sem pedidos adicionais | Aceite do gravador por E2E sintético; replay original verifica leitura, não gravação; live NOT_RUN | [contrato](../contracts/cli.md), [evidência](../contracts/evidencias/unidade-acervo.md) |
| `ies unidade retornos [--mes AAAA-MM] [--json]` | **PARCIAL WEB** (#253, em main) | Abre o calendário publicado no Controle, navega até o mês pedido e lê as tabelas de retornos com legenda conferida. | Replay original PASS 14/14. O ensaio histórico da CLI em GO e PEN3 com `--mes 2026-11` passou. Calendário deslocado sem `--mes` em treinamento: `NOT_RUN`. Paginação independente pendente de observação. | [contrato](../contracts/cli/unidade-listar-retornos.md) · [relatório](validacao-replay/2026-11-05-unidade-retornos.md) |

**#57 (página observada e `--pagina N`; em main):** `unidade
listar-processos` deixa de recusar caixa paginada: devolve a página que a
tela mostra com `total_declarado` e `faixa_observada` por tabela, zero POST;
`unidade recebidos|gerados --pagina N` (antes `--categoria T --pagina N`)
faz no máximo um POST do paginador da tabela,
com efeito `PaginaOuFiltroLembrado` e sem restauração. Live PASS em
04/11/2026 (linhas acima). Inventário das outras leituras paginadas, ainda fora da
[regra geral](../contracts/cli.md): `replay --numero-processo` recusa
página parcial (`paginas_do_controle_nao_obtidas`) porque ausência numa
página não prova ausência na caixa (`processo NUP --resumo`,
`--resultado-pesquisa-file` e `--historico-privado` foram aposentados em
04/11/2026); a lista de versões de documento só
aceita legenda igual às linhas. Alinhar cada uma exige evidência da
legenda e, para `--pagina N`, do paginador daquela tela.

**Decisão do proprietário (02/11/2026), exceção explícita à regra de
priorização:** Recebidos e Gerados são listas independentes do SEI
(paginador, total, faixa e página lembrada próprios). Por isso ganham
os subcomandos `ies unidade recebidos` e `ies unidade gerados`, os únicos
com `--pagina N`; `listar-processos` devolve o array das duas listas e
perde `--categoria` e `--pagina`, sem alias. Não é capacidade nova da
operação `unidade.listar_processos`: mesmo GET, mesmo POST e mesmas
recusas ([decisão](decisoes/unidade-listar-processos.md)). A exceção não
autoriza outros verbos.

**Visão detalhada por padrão (decisão do proprietário, 02/11/2026; em
main):** `listar-processos` lê a visão D (uma lista com colunas e a
categoria observada por processo), troca de visão sem restaurar (a sessão
fica na D; decisão do proprietário, 02/11/2026: restaurar desperdiçava
requisições), e volta a ter `--pagina N` (página da D, que fica lembrada); `--pagina-arquivo` sai. `unidade
colunas` lê o Nível de detalhe sem salvar. A
[decisão](decisoes/unidade-listar-processos.md) registra a exceção à regra
de não criar verbos para `colunas`, que integra a mesma operação.
Live: ver as linhas da tabela.

**Escrita das colunas (decisão do proprietário "B", 02/11/2026; em
main):** `unidade colunas --definir todas|LISTA [--confirmar]` é a
operação `unidade.definir_colunas`, a primeira **escrita** remota do IES: a
opção pertence ao comando já exposto (não é verbo novo) e substitui a
alternativa de salvar e restaurar a cada listagem. Sem `--confirmar`, prévia
com os campos do POST e zero escrita; com ele, um POST de salvar e um GET de
verificação, reconciliação por leitura e saída 1 para escrita não confirmada; vinda
da R, a sessão fica na D. `listar-processos` passa a sugerir
`--definir todas` para as `colunas_ausentes`; `ies setup` não aplica nada.
Offline com telas sintéticas de 12 e 11 opções; live: ver a linha de
`colunas` acima ([decisão](decisoes/unidade-definir-colunas.md),
[roteiro](validacao-live/roteiro-definir-colunas.md)).

## Consolidação pós-#206

A troca de unidade é um sexto caminho próprio, não uma flag das listas:
`ies unidade trocar SIGLA [--confirmar]` abre a tela de seleção
publicada pelo Controle, prévia sem escrita e, ao confirmar, POST,
retornos conferidos e atualização da sessão; **PASS live UFRJ**
([ensaio](validacao-live/2026-11-05-unidade-trocar.md)),
**NOT_RUN** UnB, GO e PEN.

As leituras de unidade participam do **relogin único** quando há
recusa tipada de sessão (#200), sem repetir a escrita e sem relogin
nas prévias. O [ensaio PEN4](validacao-live/2026-11-05-relogin.md)
registra a recuperação e a mudança de geração; expiração natural
segue `NOT_RUN`. Nenhum `PASS` de CI supre essa lacuna.

## Grupos de blocos da unidade

`ies unidade listar-grupos-bloco` segue a oferta do Controle e
abre o catálogo pela lista de blocos de assinatura. O replay de
Goiás leu catálogos com 10 e 11 grupos. O teste da CLI em bancada
confirma três GETs, a preservação do ID textual e a recusa de
contagem divergente. O ensaio da CLI em treinamento segue `NOT_RUN`.
[Contrato](../contracts/cli/unidade-listar-grupos-bloco.md) ·
[PR #1075](https://github.com/franklinbaldo/ies/pull/1075) ·
[Replay de Goiás](https://github.com/franklinbaldo/ies/actions/runs/47825850316)

## Lixeira da unidade

`ies unidade listar-lixeira` segue a ação ofertada pelo Controle,
confere a unidade e lê a tabela da lixeira. O replay com a leitura da
CLI passou no PEN3 (oito registros) e no PEN4 (seis registros).
A gravação de zero e de paginação e o ensaio da CLI em treinamento
seguem `NOT_RUN`.
[Contrato](../contracts/cli/unidade-listar-lixeira.md) ·
[PR #1078](https://github.com/franklinbaldo/ies/pull/1078) ·
[Replay do PEN3 e PEN4](https://github.com/franklinbaldo/ies/actions/runs/47826852149)

## Processos sobrestados da unidade

`ies unidade sobrestados` usa a oferta do Controle e confere a unidade
na lista. O replay das sete instalações leu 14 registros e dois zeros
explícitos. A gravação não informa o vínculo das linhas consultadas.
Paginação e ensaio da CLI em treinamento seguem `NOT_RUN`.
[Contrato](../contracts/cli/unidade-sobrestados.md) ·
[PR #1082](https://github.com/franklinbaldo/ies/pull/1082) ·
[Replay das sete instalações](https://github.com/franklinbaldo/ies/actions/runs/47828842020)

## Controles de prazo da unidade

`ies unidade listar-prazos` lê o catálogo oferecido no Controle em
dois GETs. O replay conferiu 37 linhas em Goiás e 10 na UnB. A CLI em
bancada confirma a navegação e preserva o identificador textual.
O ensaio da CLI em treinamento segue `NOT_RUN`.
[Contrato](../contracts/cli/unidade-listar-prazos.md) ·
[PR #1083](https://github.com/franklinbaldo/ies/pull/1083) ·
[Replay de Goiás e da UnB](https://github.com/franklinbaldo/ies/actions/runs/47829022761)

## Textos padrão da unidade

`ies unidade listar-textos-padrao` lê ID, nome e descrição dos
itens publicados no catálogo da unidade ativa. O replay passou nas
sete instalações. A bancada confirmou que o comando preserva zeros
iniciais no ID e recusa identidade divergente. O ensaio da CLI em
treinamento segue `NOT_RUN`.
[PR #1085](https://github.com/franklinbaldo/ies/pull/1085) ·
[Replay das sete instalações](https://github.com/franklinbaldo/ies/actions/runs/47831037221)

## Grupos de contatos da unidade

`ies unidade listar-grupos-contatos` lê os IDs e nomes do catálogo.
O replay conferiu 65 listas com registros em seis instalações. Páginas
sem tabela nem aviso explícito retornam erro. O Controle de Goiás da
gravação não oferece o menu. O ensaio em treinamento segue `NOT_RUN`.
[PR #1089](https://github.com/franklinbaldo/ies/pull/1089) ·
[Replay](https://github.com/franklinbaldo/ies/actions/runs/47832296628)

## Grupos de e-mail da unidade

`ies unidade listar-grupos-email` segue a oferta do Controle e
lê a página em dois GETs. O replay da lista confirmou um grupo no
PEN1, dois na UFRJ e zero explícito em Goiás. O ensaio da CLI em
treinamento segue `NOT_RUN`.
[PR #1090](https://github.com/franklinbaldo/ies/pull/1090) ·
[Replay do PEN1, UFRJ e Goiás](https://github.com/franklinbaldo/ies/actions/runs/47832334797)

## Consultar grupo de e-mail

`ies grupo-email obter GRUPO` procura pelo ID ou nome completo na lista
da unidade e lê os endereços do grupo selecionado. O replay confirmou
a consulta por nome no PEN1 e por ID na UFRJ. O teste da CLI confirmou
os três GETs do fluxo. O ensaio em treinamento segue `NOT_RUN`.
[PR #1097](https://github.com/franklinbaldo/ies/pull/1097) ·
[Replay do PEN1 e da UFRJ](https://github.com/franklinbaldo/ies/actions/runs/47836969407)

## Consultar texto padrão da unidade

`ies texto-padrao obter ID` segue o link do catálogo e confere a
unidade, o ID, o nome e a descrição no formulário de consulta. O
replay confirmou 14 detalhes em sete instalações. A CLI preserva
as variáveis e o fragmento HTML retornado. Ensaio em treinamento
`NOT_RUN`.
[PR #1101](https://github.com/franklinbaldo/ies/pull/1101) ·
[Replay das sete instalações](https://github.com/franklinbaldo/ies/actions/runs/47839488389)

## Consultar grupo de contatos

`ies grupo-contato obter GRUPO` procura por ID ou nome completo
na lista da unidade e abre o grupo publicado. O replay do PEN1
confere a identidade e quatro contatos em cada uma das duas
respostas de detalhe. Ensaio em treinamento `NOT_RUN`.
[PR #1104](https://github.com/franklinbaldo/ies/pull/1104) ·
[Replay do PEN1](https://github.com/franklinbaldo/ies/actions/runs/47839878729)

## Pesquisas salvas do usuário

`ies usuario listar-pesquisas-salvas` abre o seletor a partir da
tela de pesquisa. O replay confirmou uma pesquisa salva na UnB e
na UFRJ e zero explícito em Goiás. A CLI usa três GETs. O teste
em bancada preserva zeros iniciais no ID. Ensaio em treinamento
`NOT_RUN`.
[PR #1102](https://github.com/franklinbaldo/ies/pull/1102) ·
[Replay da UnB, de Goiás e da UFRJ](https://github.com/franklinbaldo/ies/actions/runs/47843072039)

## Criar texto padrão da unidade

`ies texto-padrao criar` oferece prévia. Na confirmação, envia
um POST e compara o ID, o nome, a descrição e o fragmento HTML
com a releitura. O replay do PEN3 conferiu o formulário, a
resposta ao cadastro e a releitura. A captura não inclui o
corpo do POST original. Ensaio em treinamento `NOT_RUN`.
[PR #1110](https://github.com/franklinbaldo/ies/pull/1110) ·
[Replay do PEN3](https://github.com/franklinbaldo/ies/actions/runs/47845844482)

## Unidades permitidas ao usuário

`ies usuario listar-unidades` consulta a lista de unidades com
permissão e identifica a unidade ativa pela sigla e pelo ID publicado. A CLI usa dois GETs e
preserva a unidade da sessão. O replay confirmou o fluxo na UnB,
na UFRJ e em Goiás. Ensaio em treinamento `NOT_RUN`.
[PR #1106](https://github.com/franklinbaldo/ies/pull/1106) ·
[Replay da UnB, da UFRJ e de Goiás](https://github.com/franklinbaldo/ies/actions/runs/47846883513)

## Grupos de acompanhamento especial

`ies unidade listar-grupos-acompanhamento` segue o Controle,
a lista de acompanhamentos e o catálogo de grupos. O replay
conferiu 8 grupos no PEN1, 239 em Goiás, 2 na UFRJ e 87 na UnB.
A bancada confirmou três GETs e preservou os acompanhamentos.
Ensaio em treinamento `NOT_RUN`.
[PR #1111](https://github.com/franklinbaldo/ies/pull/1111) ·
[Replay do PEN1, de Goiás, da UFRJ e da UnB](https://github.com/franklinbaldo/ies/actions/runs/47848336903)

## Histórico de acessos do usuário

`ies usuario listar-acessos` segue o menu do Controle até o
histórico da sessão. O replay conferiu dez registros em Goiás
e na UnB. O teste com o binário real confirmou dois GETs com
dados sintéticos. Ensaio em treinamento `NOT_RUN`.
[PR #1113](https://github.com/franklinbaldo/ies/pull/1113) ·
[Replay de Goiás e da UnB](https://github.com/franklinbaldo/ies/actions/runs/47849156244)

## Alterar texto padrão da unidade

`ies texto-padrao alterar ID` abre o formulário associado ao ID.
A confirmação na bancada envia um POST e verifica o mesmo ID,
o nome, a descrição e o HTML na releitura. O replay do PEN3
conferiu o formulário, a resposta ao POST e a releitura. A captura
não inclui o corpo da requisição original. Ensaio em treinamento
`NOT_RUN`.
[PR #1118](https://github.com/franklinbaldo/ies/pull/1118) ·
[Replay do PEN3](https://github.com/franklinbaldo/ies/actions/runs/47849382209)

## Consultar destinos na lupa

`ies unidade listar-destinos` consulta a lupa de envio ou de
bloco de assinatura por órgão, sigla, descrição e página. O
replay da UnB confirmou a lista inteira, três resultados pelo
filtro por sigla, o zero explícito e a abertura pelo bloco. A
bancada confirmou filtros, segunda página e preservação dos
grupos de envio. Os seis replays da lupa passaram, incluindo as
274 páginas de Goiás. A captura da UnB omite o corpo dos POSTs.
Ensaio da CLI em treinamento `NOT_RUN`.
[PR #1120](https://github.com/franklinbaldo/ies/pull/1120) ·
[Replays da lupa](https://github.com/franklinbaldo/ies/actions/runs/47851961714)

## Excluir texto padrão da unidade

`ies texto-padrao excluir ID` confere a oferta de exclusão na
linha selecionada. Na bancada, a confirmação envia um POST e
relê o catálogo para conferir que o ID saiu e os demais foram
preservados. O replay do PEN3 conferiu a oferta, a resposta de
redirecionamento e a releitura. A captura omite o corpo da
requisição original. Ensaio em treinamento `NOT_RUN`.
[PR #1124](https://github.com/franklinbaldo/ies/pull/1124) ·
[Replay do PEN3](https://github.com/franklinbaldo/ies/actions/runs/47853228036)

## Listar acompanhamentos especiais

`ies unidade listar-acompanhamentos` percorre todas as páginas
publicadas, mantém os filtros da sessão e restaura a página
inicial. O replay passou nas sete instalações e conferiu 850
itens em 17 páginas em Goiás e 73 em duas na UnB. A bancada
confirmou os dois POSTs de navegação, para a segunda página e
para a restauração. Ensaio da CLI em treinamento `NOT_RUN`.
[PR #1126](https://github.com/franklinbaldo/ies/pull/1126) ·
[Replay das sete instalações](https://github.com/franklinbaldo/ies/actions/runs/47854190451)
