---
type: Guide
title: Estados e transições do IES
description: Mapa dos fluxos de sessão, navegação, escrita e persistência do IES
---

# Estados e transições do IES

Use este mapa para localizar onde um comando decide avançar, recomeçar ou
parar. O estado pode vir do SEI, dos arquivos de sessão, do índice SQLite
ou de uma sequência de respostas HTTP na mesma invocação. A [matriz de
capacidades](../matriz-derivacao-cli.md) indica quais operações têm bancada,
replay ou ensaio em treinamento.

O [mapa de estados das leituras](estados-das-leituras.md) detalha as
evidências de completude, as transições de paginação e a reutilização de
documentos locais.

Os [estados da bancada](estados-da-bancada.md) mostram como o anti-IES
e o iesei guardam e servem os efeitos que a CLI confere.

Os [estados dos catálogos e do acervo](estados-dos-catalogos-e-do-acervo.md)
cobrem consultas auxiliares e a verificação das fontes de replay.

O [índice por comando](estados-por-comando.md) liga a superfície da CLI
a esses mapas e registra transições específicas de cadastro e blocos.

A [ADR 0006 — Máquinas de estado explícitas](0006-maquinas-de-estado-explicitas.md)
registra a decisão por máquinas explícitas e fronteiras fail-closed para UX, DX e AX.

## Fluxos compartilhados

| Fluxo | Onde a transição acontece | Invariante a preservar |
| --- | --- | --- |
| Configuração e perfil | A configuração resolve os caminhos de origem, Controle, cookies, credenciais e índice antes de abrir a sessão. [Configuração](../../src/configuracao.rs) | Erro de configuração ocorre antes da operação. Um perfil tem arquivos próprios. |
| Criação de perfil e cofre | O assistente consulta a chave, adquire a trava local e confirma a senha guardada antes de reservar a pasta. Em caso de erro, compensa as gravações antes de liberar a trava. [Implementação](../../src/wizard_cli.rs) · [Trava](../../src/cofre/trava.rs) · [Contrato](../../contracts/cli/wizard.md) | A pasta pertence à execução que conseguiu reservá-la. A trava coordena as edições com a mesma pasta pessoal e protege a compensação. |
| Diagnóstico local e remoto | `status` informa se os caminhos estão configurados, verifica metadados ou confere os arquivos de sessão. A consulta ao Controle é uma opção explícita. [Diagnóstico local](../../src/status_cli.rs) · [Diagnóstico Web](../../src/status_web.rs) | Um diagnóstico local publica conexão não verificada. |
| Login e renovação | A primeira leitura autentica ou retorna sessão encerrada. Sob o lock, a renovação distingue login desta invocação de geração já atualizada por outra. A leitura recomeça uma vez. [Renovação](../../src/sessao_login/relogin.rs) · [Contrato de sessão](../../contracts/cli/sessao-login.md) | Apenas sessão encerrada dispara renovação. Escritas e prévias de escrita ficam fora desse fluxo. |
| Leitura da geração local | A gravação entrega cookie, URL do Controle e marcador. A leitura confere o marcador antes e depois de obter o par e tenta de novo se ele mudou. Uma sessão preparada externamente pode chegar sem marcador. [Gravação](../../src/sessao_login/gravacao.rs) · [Bancada de concorrência](../../src/sessao_login/tests_snapshot.rs) | Uma geração registrada precisa corresponder à URL e ao cookie lidos. O leitor preserva a compatibilidade com sessões externas. |
| Troca de unidade | A resposta comprova a troca no SEI. A CLI tenta gravar a URL do Controle e invalida as ofertas da instalação no índice disponível. Se a gravação falhar, o erro informa a unidade comprovada. [Troca](../../src/unidade_trocar_cli.rs) · [Escopo do índice](0003-indice-local-unidades.md) | A sigla e o identificador precisam corresponder à ação solicitada. A coleta de ofertas da nova unidade exige que a sessão local tenha sido gravada. |
| Índice de navegação | Uma página publica um link. O índice o vincula à geração, à unidade e ao alvo. Uma resposta incompatível desmente a oferta e pode devolver a leitura à descoberta normal. [Colheita](../../src/colheita_do_controle.rs) · [Abertura](../../src/processo_obter/fluxo/links_guardados.rs) | Quando outro comando já substituiu a URL, esquecer a oferta antiga preserva a nova. |
| Disponibilidade do índice | O comando abre o banco sob demanda, usa uma transação por operação e desliga o índice da invocação se o banco falhar. A causa segue para o aviso da CLI. [Transações SQLite](../../src/indice_local.rs) · [Avisos](../../src/indice_local/falhas.rs) | Nenhuma transação do índice atravessa uma requisição HTTP. Buscas e leituras conservam os caminhos alternativos previstos em contrato. |
| Continuação de pesquisa | O ID local recupera os critérios. Um cursor da geração e da página corretas permite paginar pelo formulário oferecido. Sem cursor válido, a busca pode reconstruir a página a partir dos critérios. [Continuação](../../src/pesquisa_web/continuacao.rs) · [Envio e redescoberta](../../src/pesquisa_web/fluxo/continuacao.rs) | O ID de busca e a oferta HTTP têm vidas distintas. A próxima página publicada precisa ter número e faixa conferidos. A atualização do cursor compara o registro que leu com o atual para preservar uma mudança concorrente. |
| Preparação e confirmação | A prévia descreve o efeito possível. A confirmação deriva um formulário fresco, envia uma vez e procura evidência independente do efeito. [Submissão observada](0002-submeter-formulario-observado.md) · [Erros de escrita](../erros-tipados/escritas.md) | Uma resposta HTTP reconhecida e o efeito comprovado são fatos separados. Quando o efeito fica incerto, o erro orienta a conferência antes de repetir. |
| Gravação de arquivos | Um temporário aberto recebe os bytes. A sincronização fecha o descritor e fixa o resultado. A publicação move ou vincula o arquivo completo ao destino. [Arquivo parcial](../../src/arquivo_privado/parcial.rs) | Depois de falhar na sincronização, toda tentativa de publicar aquele parcial conserva o erro. O descarte remove o temporário e preserva o destino anterior. |
| Download e extração | A leitura valida os cabeçalhos e o corpo, calcula o hash e, conforme o pedido, extrai metadados ou publica o arquivo. [Download](../../src/anexo_documento/fluxo.rs) · [Cache documental](../../src/cache_documento.rs) | O recibo descreve o artefato efetivamente lido. Um download interrompido fica sem publicação. |

### Janela concorrente da troca de unidade

Na troca confirmada, o POST e os dois redirecionamentos são conferidos até
um Controle que mostra a unidade pedida. Só depois a CLI grava a URL desse
Controle e atualiza o marcador com o mesmo cookie; portanto, há uma janela
entre a mudança remota comprovada e a publicação local. O lock atual serializa
essa jornada com login, renovação e outra troca confirmada.
`unidade atual` e `status --verificar-controle-web` compartilham a trava
existente durante o GET. Se o escritor já detém a trava, esses comandos
terminam com `AtualizacaoDaSessaoEmAndamento`, antes de consultar o Controle.
As jornadas da caixa que podem mudar visão, página ou filtro pedem acesso
exclusivo até concluir a leitura ou a restauração. As demais leituras usam
o retrato dos arquivos.
[Fluxo da troca](../../src/unidade_trocar_cli.rs) · [Publicação](../../src/sessao_login/gravacao.rs) · [Leitura coerente](../decisoes/sessao-login/leitura-coerente-da-sessao.md)

Os testes cobrem a coerência do retrato diante da gravação concorrente e a
validação dos redirecionamentos, a leitura posterior da unidade nova e
a recusa de leitura durante uma troca iniciada no mesmo perfil. Uma leitura
iniciada antes da criação do arquivo de trava e clientes externos à mesma
trava local seguem sujeitos à mudança remota de unidade.

Se a URL nova for publicada e a atualização do marcador falhar, o leitor
recusa o par inconsistente. Um login forçado grava um par coerente. O
erro da troca indica a unidade confirmada antes da falha local.
[Teste de recuperação](../../src/sessao_login/tests_snapshot.rs)

## Estados do SEI observados pela CLI

| Área | Transições a rastrear | Código inicial |
| --- | --- | --- |
| Trabalho em processos | Aberto, concluído, reaberto, enviado e sobrestado. A unidade receptora e a origem podem ter andamentos diferentes. | [Conclusão](../../src/processo_concluir.rs), [reabertura](../../src/processo_reabrir.rs) e [envio](../../src/processo_enviar.rs) |
| Organização do processo | Atribuição, marcadores, ponto de controle, prazo, acompanhamento, relacionamento e anexação podem mudar independentemente. | [Efeitos de formulário](../../src/formulario_web/estado.rs) e [exclusão de prazo](../../src/processo_prazo_cli/exclusao.rs) |
| Documento e versões | Inclusão ou criação, edição, assinatura, movimentação e cancelamento mudam identidade, corpo, versão ou vínculo conforme a operação. | [Editor](../../src/documento_salvar_cli.rs), [histórico](../../src/documento_versoes.rs) e [movimentação](../../src/documento_mover.rs) |
| Agendamento e acesso externo | Agendar e cancelar uma publicação, ou liberar e revogar um acesso, exige comparar a linha correspondente antes e depois da ação. | [Publicações](../../src/documento_publicacoes.rs) e [acessos](../../src/processo_acessos_externos.rs) |
| Blocos | Estado do bloco, filas recebidas, destinos e membros do bloco são observações separadas. Uma transição pode manter vínculos. | [Estado](../../src/bloco_estado.rs), [disponibilização](../../src/bloco_cli/disponibilizar.rs) e [conclusão](../../src/bloco_cli/concluir.rs) |
| Catálogos e preferências | Catálogos de grupos e marcadores têm registros ativos, inativos, alterados ou removidos. Preferências da unidade e colunas do usuário têm escopos diferentes. | [Estado de marcador](../../src/marcadores_unidade_cli/estado_confirmado.rs), [grupos de blocos](../../src/grupos_bloco_cli/criar.rs) e [colunas](../../src/unidade_colunas_definir_cli.rs) |
| Bancada e dados reproduzidos | O anti-IES recebe a ação e renderiza o retorno. O iesei registra o efeito em SQLite para a próxima leitura. | [Movimentação no anti-IES](../../crates/anti-ies/src/documento_mover.rs) e [publicações no iesei](../../crates/iesei/src/publicacao_documento.rs) |

### Evidência que fecha a transição

A derivação do formulário pode falhar antes do POST. Depois da tentativa,
o transporte entrega o 302 à operação sem seguir o destino. Em HTML, o
envio interpreta a recusa da Infra antes de conferir o marcador de
resposta. Cada operação estabelece a evidência posterior que confirma
o efeito. [Envio do formulário](../../src/formulario_web.rs) ·
[Submissão observada](0002-submeter-formulario-observado.md)

| Jornada | Estado antes da ação e evidência posterior | Onde conferir |
| --- | --- | --- |
| Criar processo e reconciliar | Recusa explícita da Infra ou HTTP 4xx encerra a tentativa. Quando o efeito fica incerto, uma fotografia completa da lista de Gerados anterior ao POST permite procurar candidatos por leitura. | [Envio e causas posteriores](../../src/processo_criar/fluxo.rs) · [Reconciliação](../../contracts/cli/processo-criar/reconciliacao.md) |
| Duplicar e excluir processo | A duplicação confere a identidade e os dados da cópia. A exclusão exige a prova de ausência do processo na leitura posterior. | [Cópia](../../src/processo_duplicar/confirmacao.rs) · [Exclusão](../../src/processo_excluir/confirmacao.rs) |
| Concluir e reabrir processo | A oferta depende da situação do processo na unidade. Uma resposta ambígua pode ser reconciliada pela leitura independente da unidade de origem. A recusa explícita do SEI prevalece sobre o estado relido. | [Concluir](../../contracts/cli/processo-concluir.md#resposta-e-escrita-não-confirmada) · [Reabrir](../../contracts/cli/processo-reabrir.md#resposta-e-escrita-não-confirmada) |
| Enviar processo e limpar anotação | O envio precisa comprovar os destinos. No fluxo alternativo que limpa a anotação antes, a limpeza pode estar confirmada enquanto o envio ainda está incerto. | [Efeito parcial no envio](../../contracts/cli/processo-enviar.md#resposta-e-escrita-não-confirmada) |
| Sobrestar e retomar | O estado observado inclui a unidade que sobrestou e a oferta para retomar. A prévia e a mudança aplicada já são variantes de `EstadoDaMudanca`. A falha após o envio tem erro próprio. | [Sobrestamento](../../src/processo_sobrestar.rs) |
| Atribuir ou remover atribuição | A árvore pode exibir o usuário pedido depois de um POST cuja resposta não confirma a operação. O comando exige um aceite com identidade além da releitura. | [Atribuição](../../contracts/cli/processo-atribuir.md) |
| Marcar ou retirar marcador | A presença do marcador é avaliada pelo ID. A retirada de um marcador já ausente encerra sem alteração. Quando o POST é tentado, o aceite e a ausência na releitura são conferidos separadamente. | [Decisão](../../src/processo_marcar.rs) · [Retirada](../../src/processo_marcar/escrita.rs) |
| Relacionar ou desfazer vínculo | A prévia, o estado já atendido e a alteração conferida são variantes de `ResultadoRelacionar`. A escrita exige aceite na ação de relacionamento e uma leitura independente do vínculo esperado. | [Estados](../../src/processo_relacionar.rs) · [Confirmação](../../src/processo_relacionar/escrita.rs) |
| Anexar processo a outro | Identificar o destino e verificar a anexação usam POSTs de leitura. A confirmação exige o vínculo na lista de anexados e a releitura do processo principal. | [Anexação](../../contracts/cli/processo-anexar.md) |
| Acompanhar processo | A primeira leitura identifica os vínculos vigentes e o grupo. A releitura verifica a inclusão no grupo solicitado ou a remoção do vínculo selecionado. | [Acompanhamento](../../src/processo_acompanhar.rs) |
| Definir prazo e excluir prazo | A escrita tem alvo identificado no formulário. Após excluir, a ausência do prazo corresponde ao mesmo processo e unidade. | [Prazo](../../contracts/cli/processo-prazo.md) · [Exclusão](../../src/processo_prazo_cli/exclusao.rs) |
| Incluir documento externo | O fluxo distingue o upload aceito do cadastro comprovado. O retorno do upload fornece dados que o cadastro precisa conferir antes do envio. | [Upload e cadastro](../../src/documento_externo_incluir/fluxo_confirmar.rs) |
| Salvar versão do documento | A edição compara a versão base. A releitura confere a versão resultante e o conteúdo exigido; o contrato do editor informa quando a comprovação de seções fica parcial. | [Editor](../../contracts/cli/documento-salvar.md) |
| Assinar documento e liberar assinatura externa | A assinatura interna verifica o resultado na leitura do documento. A liberação externa procura a linha nova com os dados da autorização; o cancelamento segue a linha alvo. | [Assinatura](../../src/documento_assinar/fluxo.rs) · [Liberação externa](../../src/documento_assinaturas_externas/liberacao.rs) · [Cancelamento da autorização](../../src/documento_assinaturas_externas/cancelamento.rs) |
| Mover documento | A origem deve exibir o nó movido sem manter o documento entre os próprios documentos. O destino precisa mostrar a identidade correspondente. O recibo distingue a comprovação pelas duas árvores do reconhecimento da resposta do POST. | [Movimentação](../../src/documento_mover.rs) |
| Cancelar documento | A releitura distingue cancelamento confirmado, ausência de efeito e verificação inconclusiva. O estado inclui o identificador e o motivo do documento alvo. | [Verificação do cancelamento](../../src/documento_cancelar/fluxo.rs) |
| Enviar e-mail | A confirmação usa o andamento novo do processo como evidência posterior ao envio. O fluxo distingue esse registro da resposta de aceite do formulário. | [Envio e andamento](../../src/documento_email/web.rs) |
| Agendar e cancelar publicação | A primeira lista fornece as publicações já conhecidas. Agendar exige identificar o novo registro. Cancelar precisa confirmar a transição da publicação selecionada. | [Agendar](../../src/documento_publicacoes/agendamento.rs) · [Cancelar](../../src/documento_publicacoes/cancelamento.rs) |
| Disponibilizar, devolver e cancelar disponibilização | O estado do bloco e as linhas nas filas de destino mudam em ritmos diferentes. A devolução verifica a retirada da fila recebida; a disponibilidade restante pode pertencer a outras unidades. | [Devolução](../../contracts/cli/bloco-devolver.md) · [Cancelamento](../../contracts/cli/bloco-cancelar-disponibilizacao.md) · [Projeção das rotas simuladas](../../crates/iesei/src/blocos/vinculo.rs) |
| Concluir, reabrir e excluir bloco | Concluir e reabrir verificam o estado publicado na lista da unidade. Excluir verifica a retirada da identidade e dos destinos do bloco. | [Concluir](../../contracts/cli/bloco-concluir.md) · [Reabrir](../../contracts/cli/bloco-reabrir.md) · [Excluir](../../contracts/cli/bloco-excluir.md) |
| Excluir grupo de envio | A confirmação usa o plano da prévia e compara a fotografia guardada com a lista atual. Mudança na lista pode invalidar o plano antes de escrever. | [Plano e conferência](../../src/grupo_envio_cli/excluir.rs) |

Na bancada, a sessão sintética também tem estado próprio. O iesei guarda
a recusa ou a identidade por instalação e cenário. O anti-IES consulta
esse estado antes de despachar rotas protegidas. [Estado da sessão
sintética](../../crates/iesei/src/acesso_sessao.rs) · [Despacho no
anti-IES](../../crates/anti-ies/src/rotas/sessao.rs)

## Decisões de implementação

1. Nomeie um estado em Rust quando o mesmo valor representa resultados com
   transições diferentes. Exemplo: um descritor fechado pode resultar em
   sincronização concluída ou falha. Cada caso passou a ter um estado próprio.
2. Preserve os campos JSON, códigos de saída e textos de ação quando a
   mudança organiza apenas os estados internos. A [referência de
   erros](../erros-tipados.md) identifica os motivos que a CLI já publica.
3. Antes de compartilhar uma máquina entre operações, compare as fontes que
   provam cada transição. Use o contrato específico quando a confirmação
   depende de uma combinação diferente de respostas.

O mapa cobre os fluxos compartilhados e as transições detalhadas acima.
As demais linhas de domínio são pontos de partida para conferir as
variantes por comando e por instalação.

A leitura de sessão sem marcador mantém compatibilidade com sessões
externas. Quando o IES publica a primeira geração, instala um marcador
inicial antes de substituir o par anterior. A leitura aceita o par
anterior enquanto corresponde ao marcador, recusa o par misto e aceita
o novo par assim que a publicação termina. [Decisão de leitura
coerente](../decisoes/sessao-login/leitura-coerente-da-sessao.md#lacuna-sessão-sem-marcador)
· [Publicação da sessão](../../src/sessao_login/gravacao.rs)
