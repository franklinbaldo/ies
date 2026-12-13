---
type: Contract
title: Contrato da CLI IES
description: Regras publicas provisórias da interface de linha de comando
---

# Contrato CLI do IES — fundação provisória

A interface CLI é a especificação primária; a implementação será guiada pelos
testes e pelas instalações reais.
## Invariantes

- Interface exclusivamente CLI, em português, orientada por substantivos e verbos de domínio.
- `ies <substantivo> NUMERO` lê; `ies <substantivo>` sem argumentos mostra ajuda.
- Não existe `agir`, `Action` ou `PageModel` como contrato público.
- `--json` e `--unidade` são globais. `--json` forma só a saída de sucesso.
  `--unidade` é pré-condição conferida na tela, nunca um rótulo ecoado.
- Falha (#695): o erro tipado sobe até `main` e sai em stderr como
  `Error: <Erro> { campos }` (o `Debug` do erro, com a cadeia de causas);
  stdout fica vazio, também com `--json`. Não há `codigo`, `retentavel` nem
  mensagem paralela: o nome do erro é a mensagem. Credenciais nunca aparecem no
  `Debug` (os tipos que as carregam o redigem). Combinação inválida de
  argumentos que o clap não declara sai pelo próprio clap (`UsoInvalido`),
  com saída 2.
- Sucesso reconciliado: quando a releitura comprova uma escrita cujo POST
  respondeu fora do observado, `falha_do_envio` (ou `falha_do_salvar`) é o
  mesmo `Debug` do erro tipado do POST, como string; por exemplo
  `"Envio(Transporte(Status(StatusHttpRecusado { status: 500, … })))"` ou
  `"RedirecionamentoNaoReconhecido"`. Respostas 200 (validação da Infra,
  página de exceção) carregam só a mensagem do SEI, nunca um status.
- Avisos do índice local (#786): a falha que o índice detecta (banco que
  não abre, entrada recusada antes da gravação, estado ilegível) não muda o
  resultado nem o código de saída. No sucesso, `--json` traz `avisos`, um
  array tipado (`{"falha": "banco", "causa": {"erro": "diretorio_nao_privado"}}`,
  `{"falha": "registro_recusado", "causa": "nup_invalido"}`), omitido quando
  vazio; sem `--json`, uma linha `Aviso do índice: …` por falha em stderr.
  Erros SQLite incluem `causa.etapa` e, se disponível, `causa.codigo_sqlite`.
  Nunca caminho, URL, cookie ou `infra_hash`. `IES_SEM_INDICE` não é falha.
- Códigos de saída: 0 sucesso (escrita confirmada por releitura), 1 falha (inclusive escrita não confirmada), 2 uso inválido.
- Escritas exigem prévia, confirmação e releitura. Sem repetição automática. [Erros](../docs/erros-tipados/escritas.md#catálogos).
- Comportamentos são mapeados empiricamente em instalações reais do SEI.
- Esta superfície de demonstração não é integral: o inventário será aprovado comando a comando.

A [matriz de evidências](evidencias/README.md) relaciona operações
registradas pelo Todos a cassettes, mas **não equivale a aprovação dos
contratos desta CLI**. Contrato e evidência são fontes distintas.

## Independência de implementação

O contrato descreve somente comportamento e efeitos observáveis.
A decisão de usar REST, SOAP ou HTML pertence a um adaptador específico
e precisa de [evidência comparativa](../docs/arquitetura/0001-rotas-por-evidencia.md).
Nenhum método HTTP, resultado de uma API não habilitada ou mecanismo
legado do Todos faz parte do contrato público por pressuposição.

## Primeiro recorte, com acesso Web estritamente limitado

- `ies processo comentarios NUP` e `ies processo comentar NUP --texto T [--confirmar]` ([contrato de comentários](cli/processo-comentarios.md))
- `ies processo pontos-de-controle NUP` ([consulta de pontos de controle](cli/processo-pontos-de-controle.md))
- `ies processo ponto-de-controle NUP --ponto ID_OU_ROTULO` ([alteração de ponto de controle](cli/processo-ponto-de-controle.md))
- `ies processo acessos-externos NUP` ([consulta de acesso externo](cli/processo-acessos-externos.md))
- `ies processo liberar-acesso-externo NUP` ([liberação de acesso externo](cli/processo-liberar-acesso-externo.md))
- `ies processo juntar NUP --arquivo ARQ --tipo TIPO [--formato nato-digital|digitalizado] [--tipo-conferencia C] [--data D] [--numero-documento N] [--nome-na-arvore T] [--observacao T] [--acesso P] [--hipotese-legal H]` ([juntar](cli/processo-juntar.md))
- `ies processo cancelar-acesso-externo` ([cancelamento](cli/processo-cancelar-acesso-externo.md))
- [Comandos de blocos](cli/blocos.md)
- [Alterar propriedades cadastrais de um documento](cli/documento-alterar.md)
- [Painel de Controle da unidade](cli/unidade-painel.md)

- [`ies cadastro listar-tipos-processo`](cli/cadastro-listar-tipos-processo.md)
- [`ies processo duplicar NUP --documento NUMERO [--documento NUMERO ...]`](cli/processo-duplicar.md)
- `ies processo NUP`
- `ies processo buscar TERMO [--pagina N]` (pesquisa Web: GET + GET + POST;
  `--pagina N` acrescenta um POST de `navegar()`)
- `ies documento NUMERO [--versao N] [--saida DIR]` (versão N pela lista
  da barra, Refs #88; com `--saida`, foto `DOC.vN.html` do interno
  ou arquivo original do externo, idempotentes, #207)
- `ies documento buscar TERMO [--pagina N]` (a mesma pesquisa Web, em
  documentos: GET + GET + POST; `--pagina N` acrescenta um POST)
- `ies unidade listar-processos [--pagina N]` (visão detalhada com colunas;
  a sessão fica na D, sem restaurar; decisões do proprietário, 02/11/2026)
- `ies unidade recebidos [--pagina N]` e `ies unidade gerados [--pagina N]`
  (uma lista; decisão do proprietário, 02/11/2026)
- [`ies unidade estatisticas --de AAAA-MM-DD --ate AAAA-MM-DD`](cli/unidade-estatisticas.md) consulta os totais publicados da unidade ativa.
- `ies unidade acervo --em AAAA-MM-DD [--saida ARQUIVO]` (acervo histórico
  da unidade ativa; `--unidade` confere a identidade). Sem `--saida`, o JSON
  contém unidade, data civil `DD/MM/AAAA`, origem, total_declarado,
  linhas_observadas, nups_distintos, processos e requisicoes. Preserva
  linhas repetidas; mês e ano da linha não são a data da fotografia.
  A consulta e paginação podem alterar filtro/página da sessão; sem retry
  de POST e sem promessa de snapshot transacional. A exportação só ocorre
  após cobertura verificada, sem pedidos adicionais. Use `./acervo.json`
  ou caminho com diretório existente; nome sem pai é recusado. Não cria
  diretórios nem sobrescreve destino (inclusive link simbólico final);
  modo 0600 no Unix, diretório escolhido sob responsabilidade da pessoa.
  Com `--saida`, o arquivo recebe o objeto JSON integral mesmo sem `--json`;
  o stdout JSON é apenas o recibo com `arquivo: gravado`, `bytes` e
  `escopo: acervo_historico_verificado`. Erro de gravação ocorre após a leitura;
  não implica ausência de requisições. Sem atestado de execução ao vivo.
- `ies unidade colunas` (Nível de detalhe, só leitura) e
  `ies unidade colunas --definir todas|LISTA [--confirmar]` (escrita da
  preferência de colunas, com prévia, confirmação e verificação)
- [`ies processo enviar-email`](cli/processo-enviar-email.md) prepara a correspondência com ou sem anexos e relê o histórico.
- [`ies documento incluir`](cli/documento-incluir.md) cria um documento interno em cada processo selecionado na caixa.
- [`ies documento enviar-email`](cli/documento-enviar-email.md) prepara o envio e confere o histórico após confirmação.
- [`ies grupo-email alterar`](cli/grupo-email-alterar.md) altera um ID e relê os membros.
- [`ies grupo-email excluir`](cli/grupo-email-excluir.md) remove um ID e confere a lista relida.
- [`ies grupo-email criar`](cli/grupo-email-criar.md) cadastra um grupo e relê seus membros.
- [`ies unidade listar-grupos-email`](cli/unidade-listar-grupos-email.md)
- [`ies unidade listar-prazos`](cli/unidade-listar-prazos.md)
- [`ies unidade desempenho`](cli/unidade-desempenho.md)
  (lê a página publicada de controles de prazo)
- [`ies unidade listar-acompanhamentos`](cli/unidade-listar-acompanhamentos.md)
- [`ies grupo-acompanhamento excluir`](cli/grupo-acompanhamento-excluir.md)
- [`ies grupo-acompanhamento alterar`](cli/grupo-acompanhamento-alterar.md)
- [`ies grupo-acompanhamento criar`](cli/grupo-acompanhamento-criar.md)
- [`ies unidade listar-grupos-acompanhamento`](cli/unidade-listar-grupos-acompanhamento.md)
- [`ies unidade listar-grupos-bloco`](cli/unidade-listar-grupos-bloco.md)
  (lista a página de grupos publicada pela tela de blocos de assinatura)
- [`ies grupo-bloco criar`](cli/grupo-bloco-criar.md) cadastra um grupo de blocos.
- [`ies grupo-bloco alterar`](cli/grupo-bloco-alterar.md) renomeia o mesmo grupo.
- [`ies grupo-bloco excluir`](cli/grupo-bloco-excluir.md) exclui um grupo da unidade.
- `ies unidade trocar SIGLA [--confirmar]` (troca a unidade da sessão para
  toda a conta, com prévia e verificação pelo Controle novo;
  [contrato](cli/unidade-trocar.md))
- `ies marcador listar [--inativos]` (catálogo da unidade; GET na vista correspondente, troca e restauração temporária S/N quando necessário; não percorre páginas; [contrato](cli/marcador-listar.md))
- `ies marcador listar-processos --id ID [--categoria recebidos|gerados --pagina N]` (visão R na bancada e treinamento de Goiás; consulta com POST de filtro, paginação opcional de uma categoria e restauração verificada do filtro anterior, não da posição da caixa; [contrato](cli/marcador-listar-processos.md))
- `ies marcador criar --nome N --cor C [--descricao D] [--confirmar]` (prévia experimental, confirmação sintética; [contrato](cli/marcador-criar.md))
- `ies marcador alterar --id ID [--nome N] [--cor C] [--descricao D] [--confirmar]` (bancada sintética; [contrato](cli/marcador-alterar.md))
- `ies marcador desativar|reativar --id ID [--confirmar]` (bancada sintética; [contrato](cli/marcador-estado.md))
- `ies marcador excluir --id ID [--confirmar]` (bancada sintética; [contrato](cli/marcador-excluir.md))
- `ies processo marcar NUP --marcador ID#NOME|--retirar ID#NOME [--texto T] [--confirmar]` (prévia e idempotência pela leitura Web; escrita ainda fechada, [contrato](cli/processo-marcar.md))
- `ies processo sobrestar NUP --motivo TEXTO [--confirmar]` e
  `ies processo retomar NUP [--confirmar]` ([contrato parcial](cli/processo-sobrestar.md):
  prévia Web; `--confirmar` com uma escrita e verificação por releitura, saída 1 se não confirmada)
- `ies processo enviar NUP (--para SIGLA|--grupo ID) [--manter-aberto] [--retorno-ate DATA|--retorno-dias N [--retorno-dias-uteis]] [--confirmar]` ([contrato](cli/processo-enviar.md))
- `ies processo ciente NUP [--confirmar]` (ciência Web: um GET mutador,
  releitura da árvore e da lista; [contrato](cli/processo-ciente.md); #271)
- `ies documento ciente NUMERO [--confirmar]` (GET único da ciência e verificação pela Lista de Ciências do documento; [contrato](cli/documento-ciente.md); #271)
- `ies documento mover DOC --para NUP --motivo TEXTO [--confirmar]` (prévia e movimentação com releitura bilateral; [contrato](cli/documento-mover.md))
- `ies documento cancelar NUMERO --motivo TEXTO [--confirmar]` (prévia e cancelamento Web irreversível, um POST com verificação pela árvore; [contrato](cli/documento-cancelar.md))
- `ies documento assinar NUMERO [--cargo TEXTO] [--confirmar]` (assinatura
  com a senha do login, prévia e verificação pela caneta da árvore;
  [contrato](cli/documento-assinar.md))
- `ies documento salvar NUMERO [--versao N] [--vincular-referencias] [--confirmar]` (prévia local e salvamento Web com reconciliação; [contrato](cli/documento-salvar.md))
- `ies documento referencias --arquivo HTML [--proprio DOC] [--nup NUP]`
  (inventário local de candidatos, [contrato experimental](cli/documento-referencias.md); #856)
- `ies indice caminho` (caminho do SQLite local, sem abrir banco ou consultar SEI)
- `ies unidade listar`/`pesquisar` (lista da lupa/SQLite; [contratos](cli/unidade-listar.md))
- `ies unidade listar-destinos` ([lupa com filtros e paginação](cli/unidade-listar-destinos.md))
- `ies status` (opção `--verificar-arquivos` confere metadados locais sem rede)
- `ies setup`

- `ies login [--forcar]` (login Web na instalação configurada; grava a sessão
  nos arquivos privados)
- `ies credenciais salvar|status|excluir --origem URL --usuario LOGIN`
  (senha do login no cofre do sistema operacional, sem rede;
  [contrato](cli/credenciais.md))
- `ies wizard [--perfil NOME]` (assistente que cria um perfil local em
  `~/.ies/<perfil>`, sem rede, com a senha no cofre;
  [contrato](cli/wizard.md))
- [`ies esquema`](cli/esquema.md) lista os comandos disponíveis e a versão em JSON.

## Configurar caminhos locais

Veja o [contrato de configuração local](cli/setup.md) para os caminhos exigidos, as permissões e os erros de setup e status.

## Contratos iniciais de leitura

- [processo.obter](cli/processo-obter.md): leitura do processo e projeções.
- [processo.alterar](cli/processo-alterar.md): alteração cadastral do processo.
- [processo.buscar](cli/processo-buscar.md): pesquisa Web por protocolo com a
  sessão de `ies login` (processo único, lista com total e faixa ou "sem
  resultado").
- [documento.obter](cli/documento-obter.md): conteúdo de um ou mais documentos;
  [versões e cópia de trabalho](cli/documento-obter-versoes.md).
  O externo usa o [GET binário](cli/documento-obter-externo.md), com
  subcódigos próprios (`ErroAnexo::TipoNaoPermitido`,
  `ErroAnexo::AcimaDoLimite`, `ErroAnexo::RecusadoPeloSei` e afins).
- [assunto.buscar](cli/assunto-buscar.md) e [contato.buscar](cli/contato-buscar.md) consultam as sugestões da tela de pesquisa.
- [texto_padrao.alterar](cli/texto-padrao-alterar.md) altera um ID da unidade ativa e confirma o detalhe relido.
- [texto_padrao.criar](cli/texto-padrao-criar.md) cadastra um texto padrão da unidade e confirma pelo detalhe relido.
- [texto_padrao.excluir](cli/texto-padrao-excluir.md) remove um ID do catálogo após confirmação e confere a lista relida.
- [texto_padrao.obter](cli/texto-padrao-obter.md) lê o conteúdo publicado para um ID da unidade ativa.
- [unidade.listar_textos_padrao](cli/unidade-listar-textos-padrao.md) lê a tabela de textos padrão oferecida no menu da unidade.
- [documento.buscar](cli/documento-buscar.md): pesquisa Web em documentos pelo número SEI.
- [documento.listar_publicacoes](cli/documento-listar-publicacoes.md) lê a lista publicada na barra do documento.
- [documento.listar_versoes](cli/documento-listar-versoes.md) lê o histórico de versões publicado na barra do documento.
- [documento.criar_relacionada](cli/documento-criar-relacionada.md) usa a oferta de um documento publicado.
- [documento.assinaturas_externas](cli/documento-assinaturas-externas.md) lê as liberações publicadas na barra do documento.
- [documento.liberar_assinatura_externa](cli/documento-liberar-assinatura-externa.md) permite a um usuário externo cadastrado assinar um documento.
- [documento.cancelar_assinatura_externa](cli/documento-cancelar-assinatura-externa.md) cancela a liberação selecionada e relê a lista.
- [documento.comentarios](cli/documento-comentarios.md) lê a lista publicada na barra do documento.
- [documento.salvar](cli/documento-salvar.md): prévia local de cópia versionada, sem confirmação remota.
- [unidade.listar_processos](cli/unidade-listar-processos.md): caixa de processos;
  [visão detalhada](cli/unidade-listar-processos-visao-detalhada.md),
  [listas Recebidos e Gerados](cli/unidade-recebidos-gerados.md) com forma única
  e [colunas do Nível de detalhe](cli/unidade-colunas.md).
- [unidade.listar_sobrestados](cli/unidade-sobrestados.md) consulta os sobrestamentos da unidade ativa.
- [grupo_contato.obter](cli/grupo-contato-obter.md) consulta um grupo e seus contatos pelo ID ou nome.
- [grupo_contato.excluir](cli/grupo-contato-excluir.md) exclui individualmente pelo ID.
- [grupo_contato.criar](cli/grupo-contato-criar.md) cadastra um grupo com um ou mais contatos existentes.
- [grupo_contato.alterar](cli/grupo-contato-alterar.md) altera nome, descrição e/ou contatos de um grupo (substituição, `--adicionar`, `--remover`).
- [grupo_email.obter](cli/grupo-email-obter.md) consulta um grupo e seus endereços pelo ID ou nome.
- [unidade.listar_grupos_contatos](cli/unidade-listar-grupos-contatos.md) consulta os grupos de contatos publicados no menu da unidade.
- [unidade.definir_colunas](cli/unidade-definir-colunas.md): escrita do Nível de
  detalhe; sem `--confirmar`, prévia sem POST de salvar; escrita não confirmada sai com 1.
- [unidade.trocar](cli/unidade-trocar.md): troca da unidade da sessão; prévia
  sem POST, escrita não confirmada sai com 1; vale para todos os agentes da sessão.
- [indice.caminho](cli/indice-caminho.md): descoberta local do SQLite, sem rede.
- [sessao.login](cli/sessao-login.md): `ies login`, credenciais em arquivo
  `0600` (sem `senha=`, a senha vem do [cofre](cli/credenciais.md)), um GET de conferência da sessão gravada, redirecionamentos só no
  host da instalação e gravação atômica por geração, sob lock.

Os comandos `ies unidade listar-processos`, `recebidos`, `gerados` e
`colunas` têm **leitura HTTP restrita da caixa Web**, com sessão já existente
(gravada por `ies login` ou à mão) e origem HTTPS explicitamente autorizada.
Sessão vencida é falha tipada; com o arquivo
de credenciais do `ies login`, a leitura reloga **uma vez** e recomeça
([relogin único nas leituras](cli/sessao-login.md#relogin-único-nas-leituras)).
Não fazem escrita; a única escrita é `colunas --definir … --confirmar`, que
nunca reloga. Os POSTs previstos são os de `--pagina N` (abaixo)
e os da **troca de visão** R↔D, sem volta: a sessão fica na visão que o
comando precisou ([visão detalhada](cli/unidade-listar-processos-visao-detalhada.md)).
Sem esses insumos, a falha é o erro tipado da configuração ou da sessão
(por exemplo `UrlDoControleIlegivel(Ausente)`), saída 1, sem rede.

`ies processo buscar TERMO` usa a mesma sessão e as mesmas travas: segue só o
link `protocolo_pesquisar` publicado pelo Controle; seus POSTs são o da
pesquisa e, com `--pagina N`, um de `navegar()`, sem restaurar a página ou o
filtro lembrados ([contrato](cli/processo-buscar.md)).

[`ies usuario listar-pesquisas-salvas`](cli/usuario-listar-pesquisas-salvas.md)
lista as pesquisas salvas da sessão atual.

[`ies usuario listar-unidades`](cli/usuario-listar-unidades.md)
lista as unidades com permissão da conta em uso.

[`ies usuario listar-acessos`](cli/usuario-listar-acessos.md) consulta o histórico publicado para o usuário da sessão.

## Replay de cassettes: fora da CLI pública

Não há `ies replay`: o subcomando é erro de uso (saída 2). O binário de
produção usa `zip` para conferir a exportação de processos e deixa a leitura
das cassettes e o uso de `sha1` a cargo dos testes. O replay do acervo
público são os testes `#[ignore]` `*::acervo*` do crate, que passam as
respostas gravadas pelos **mesmos leitores** dos comandos, offline; o
[script `scripts/replay`](../scripts/replay) os lista (sem argumentos) e os
executa (`scripts/replay FILTRO`). Como usar: [cassettes](../docs/cassettes.md#replay-do-acervo);
por quê e o que cada opção antiga virou:
[decisão](../docs/decisoes/acervo/replay-fora-da-cli.md).

## Recusas HTTP e mensagem do SEI

As recusas de resposta do GET (um erro por fato) e o status e a
mensagem do SEI nas recusas HTTP estão em
[recusas HTTP](cli/recusas-http.md).

## Registro de andamento

[Contrato do comando processo andamento](cli/processo-andamento.md).

## Partes do contrato

- [Leituras paginadas](cli/leituras-paginadas.md): página observada por padrão e --pagina N nas leituras do Controle.
- [Diagnóstico do Controle](cli/diagnostico-controle.md): diagnóstico opt-in do Controle de Processos Web e unidade esperada.
- [Transporte HTTPS e relogin](cli/transporte-https.md): um cliente HTTPS com o proxy do ambiente em todos os comandos e o relogin único nas leituras.
- [Escritas do processo](cli/escritas-do-processo.md): resumo de concluir, reabrir e enviar o processo, com os subcódigos próprios.
