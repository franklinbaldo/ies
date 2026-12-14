---
type: Guide
title: Inventário de estados da superfície da CLI
description: Comandos canônicos, decisões observáveis e fontes para auditar as transições
---

# Inventário de estados da superfície da CLI

Cada entrada canônica declarada no Clap aparece uma vez na primeira
coluna. As entradas de domínio indicam a leitura direta ou o despacho
para subcomandos. As opções que mudam uma jornada estão nos contratos e
nos mapas vinculados. O teste de cobertura confere os caminhos dos
comandos. As evidências de comportamento ficam na [matriz de
capacidades](../matriz-derivacao-cli.md).

## Perfil e comandos locais

| Comandos | Estado que determina a próxima ação |
| --- | --- |
| `ies setup`, `ies wizard` | A configuração e o assistente verificam os caminhos locais. O assistente também coordena a reserva da pasta e a edição do cofre. [Perfil e cofre](estados-por-comando.md#perfil-sessão-e-cofre) |
| `ies credenciais`, `ies credenciais salvar`, `ies credenciais status`, `ies credenciais excluir` | O comando selecionado consulta ou altera a entrada do cofre. A exclusão distingue a ausência anterior da retirada comprovada. [Credenciais](../../contracts/cli/credenciais.md) |
| `ies login`, `ies status` | O login pode reutilizar uma sessão verificada ou publicar nova geração. O diagnóstico seleciona a evidência local ou o Controle Web. [Sessão](estados-por-comando.md#perfil-sessão-e-cofre) |
| `ies indice`, `ies indice caminho` | A localização do índice distingue configuração e desativação. A abertura do banco ocorre em outros fluxos. [Índice](../../contracts/cli/indice-caminho.md) |
| `ies esquema` | A declaração do Clap fornece nomes e versão ao recibo. [Esquema](../../src/esquema_cli.rs) |

## Processos

| Comandos | Estado que determina a próxima ação |
| --- | --- |
| `ies processo`, `ies processo buscar` | A identidade pode vir do índice, da caixa ou da pesquisa. A cobertura decide se a árvore sustenta a leitura completa. A pesquisa pode continuar por um cursor associado à próxima página. [Leituras](estados-das-leituras.md) |
| `ies processo criar`, `ies processo duplicar`, `ies processo excluir` | Criar ou duplicar exige identificação do novo processo. Excluir exige a prova de remoção do alvo. [Provas de criação, duplicação e exclusão](estados-do-ies.md#evidência-que-fecha-a-transição) |
| `ies processo alterar` | Campos cadastrais, nível de acesso e vínculos têm comparações próprias na releitura do mesmo cadastro. [Alteração](../../contracts/cli/processo-alterar.md) |
| `ies processo exportar`, `ies processo juntar` | A exportação publica o artefato verificado. A juntada distingue os arquivos confirmados, o item incerto e os demais itens ainda sem tentativa. [Exportação](estados-das-leituras.md) · [Juntada](../../contracts/cli/processo-juntar.md) |
| `ies processo acessos-externos`, `ies processo liberar-acesso-externo`, `ies processo cancelar-acesso-externo` | A lista fornece a identidade e o estado de cada autorização. A releitura diferencia a autorização nova da remoção da linha selecionada. [Acessos externos](../../src/processo_acessos_externos.rs) |
| `ies processo comentarios`, `ies processo comentar`, `ies processo anotar`, `ies processo andamento` | Comentários, anotação e histórico têm estados independentes. A releitura precisa confirmar o texto e a posição ou identidade correspondente à escrita. [Formulário, lista e histórico](estados-por-comando.md#formulário-lista-e-histórico) |
| `ies processo pontos-de-controle`, `ies processo ponto-de-controle` | O cadastro oferece as opções e o ponto atual. A atualização compara o ponto solicitado com o valor relido no mesmo processo. [Ponto de controle](../../src/processo_pontos_de_controle/alterar.rs) |
| `ies processo enviar`, `ies processo enviar-email` | A tramitação compara abertura nas unidades e pode confirmar a remoção de anotação em etapa separada. O e-mail usa o andamento novo como prova posterior. [Confirmações](estados-do-ies.md#evidência-que-fecha-a-transição) |
| `ies processo acompanhar`, `ies processo marcar`, `ies processo atribuir` | O vínculo existente determina a prévia ou a ação. A confirmação usa a identidade do vínculo ou da atribuição na nova leitura. [Organização do processo](estados-do-ies.md#evidência-que-fecha-a-transição) |
| `ies processo concluir`, `ies processo reabrir`, `ies processo sobrestar`, `ies processo retomar` | A situação observada está vinculada à unidade. A ação da barra e a situação relida determinam o efeito comprovado. [Transições da situação](estados-do-ies.md#evidência-que-fecha-a-transição) |
| `ies processo prazo`, `ies processo ciente`, `ies processo cancelar-reabertura` | O prazo pode estar ausente, em dias, em data ou concluído. A reabertura programada pode estar agendada ou ausente. A ciência pode estar pendente ou registrada. Cada mudança precisa de releitura no mesmo escopo. [Prazo](../../contracts/cli/processo-prazo.md) · [Cancelar reabertura](../../contracts/cli/processo-cancelar-reabertura.md) · [Ciência](../../contracts/cli/processo-ciente.md) |
| `ies processo relacionar`, `ies processo anexar`, `ies processo favoritar` | A consulta identifica o destino. A escrita exige aceite e releitura que confirma o vínculo ou favorito e preserva os anteriores aplicáveis. [Escritas em etapas](estados-por-comando.md#escritas-com-mais-de-uma-etapa) |

## Documentos

| Comandos | Estado que determina a próxima ação |
| --- | --- |
| `ies documento`, `ies documento buscar` | A busca obtém candidatos e a árvore prova a identidade. O resultado de leitura pode incluir conteúdo, indisponibilidade ou referência a versão específica. [Leituras](estados-das-leituras.md) |
| `ies documento incluir`, `ies documento incluir-externo`, `ies documento criar` | Os fluxos de geração em lote, upload externo e cópia editável têm etapas e recibos independentes. [Escritas em etapas](estados-por-comando.md#escritas-com-mais-de-uma-etapa) |
| `ies documento alterar`, `ies documento excluir`, `ies documento cancelar` | A identidade e a forma da oferta antecedem a escrita. A releitura verifica alteração cadastral, ausência comprovada ou cancelamento do documento. [Confirmações](estados-do-ies.md#evidência-que-fecha-a-transição) |
| `ies documento comentar`, `ies documento comentarios`, `ies documento ciente` | A leitura de cada lista pertence ao próprio documento. A confirmação conserva a identidade do comentário ou da ciência. [Formulário, lista e histórico](estados-por-comando.md#formulário-lista-e-histórico) |
| `ies documento enviar-email` | A confirmação compara a ocorrência nova no histórico com a resposta do formulário. [E-mail](../../src/documento_email/web.rs) |
| `ies documento assinar`, `ies documento assinaturas-externas`, `ies documento liberar-assinatura-externa`, `ies documento cancelar-assinatura-externa` | Assinatura interna e autorização externa têm estados próprios. A lista relida confirma a liberação ou a mudança da autorização selecionada. [Assinaturas](estados-do-ies.md#evidência-que-fecha-a-transição) |
| `ies documento listar-publicacoes`, `ies documento agendar-publicacao`, `ies documento cancelar-publicacao`, `ies documento criar-relacionada`, `ies documento favoritar` | A publicação fornece a identidade e o estado do agendamento. O documento relacionado ou favorito depende da oferta da árvore e da comprovação posterior. [Publicações](../../src/documento_publicacoes.rs) · [Documento relacionado](../../contracts/cli/documento-criar-relacionada.md) · [Favorito](../../contracts/cli/documento-favoritar.md) |
| `ies documento salvar`, `ies documento listar-versoes`, `ies documento referencias` | A versão base orienta o salvamento e a releitura confere o resultado. O inventário de referências lê o HTML local e publica candidatos. [Versões e referências](estados-do-ies.md#evidência-que-fecha-a-transição) · [Referências](../../contracts/cli/documento-referencias.md) |
| `ies documento mover` | A comprovação compara as árvores da origem e do destino para a mesma identidade documental. [Movimentação](../../contracts/cli/documento-mover.md) |

## Unidade, usuário e pesquisa auxiliar

| Comandos | Estado que determina a próxima ação |
| --- | --- |
| `ies unidade`, `ies unidade atual`, `ies unidade trocar` | A unidade observada delimita as consultas. A troca depende da oferta válida e da releitura da unidade solicitada. [Consultas da unidade](estados-das-leituras.md#consultas-da-unidade-ativa) · [Troca](../../contracts/cli/unidade-trocar.md) |
| `ies unidade recebidos`, `ies unidade gerados`, `ies unidade listar-processos`, `ies unidade colunas` | Visão, faixa e colunas publicadas orientam a leitura. A definição de colunas exige comprovar a configuração salva. [Caixa e paginação](estados-das-leituras.md) |
| `ies unidade listar`, `ies unidade pesquisar`, `ies unidade listar-destinos` | As consultas locais usam as unidades observadas. A atualização do índice e a lupa dependem de escopo e cobertura da oferta Web. [Índice e lupa](../../contracts/cli/unidade-listar.md) · [Destinos](../../contracts/cli/unidade-listar-destinos.md) |
| `ies unidade listar-lixeira`, `ies unidade painel`, `ies unidade desempenho` | Lixeira, painel e desempenho conferem unidade e estrutura. A lixeira verifica total e linhas. O desempenho confere período e modo. [Consultas da unidade](estados-das-leituras.md#consultas-da-unidade-ativa) |
| `ies unidade acervo`, `ies unidade estatisticas`, `ies unidade retornos`, `ies unidade listar-prazos`, `ies unidade listar-reaberturas`, `ies unidade sobrestados` | Período, calendário, unidade e cobertura determinam os totais, retornos e listas publicados. [Consultas auxiliares](estados-dos-catalogos-e-do-acervo.md#consultas-auxiliares) · [Prazos e retornos](estados-das-leituras.md) |
| `ies unidade listar-acompanhamentos`, `ies unidade listar-atribuicoes`, `ies unidade listar-favoritos`, `ies unidade listar-grupos-acompanhamento`, `ies unidade listar-grupos-bloco`, `ies unidade listar-grupos-email`, `ies unidade listar-grupos-contatos`, `ies unidade listar-grupos-favorito`, `ies unidade listar-textos-padrao` | Cada catálogo exige sua oferta e unidade. Listagens paginadas também conferem total, faixa e identidades. [Consultas](estados-das-leituras.md#consultas-da-unidade-ativa) · [Catálogos](estados-dos-catalogos-e-do-acervo.md) |
| `ies usuario`, `ies usuario listar-acessos`, `ies usuario listar-pesquisas-salvas`, `ies usuario listar-unidades` | Acessos, pesquisas salvas e unidades têm provas diferentes para contagem, identidade e presença da unidade ativa. [Consultas auxiliares](estados-dos-catalogos-e-do-acervo.md#consultas-auxiliares) |
| `ies base-conhecimento`, `ies base-conhecimento buscar`, `ies cadastro`, `ies cadastro listar-tipos-processo`, `ies cadastro listar-tipos-documento`, `ies cadastro listar-tipos-documento-externo`, `ies cadastro listar-hipoteses-legais`, `ies assunto`, `ies assunto buscar`, `ies contato`, `ies contato buscar` | O formulário oferece a busca ou catálogo. A interpretação distingue lista observada, consulta incompleta e identidade selecionável. [Consultas auxiliares](estados-dos-catalogos-e-do-acervo.md#consultas-auxiliares) |

## Blocos, grupos, marcadores e textos

| Comandos | Estado que determina a próxima ação |
| --- | --- |
| `ies bloco`, `ies bloco listar`, `ies bloco criar`, `ies bloco alterar` | A caixa informa o estado do bloco. A criação confere a nova identidade e a alteração relê a lista de destinos. [Vínculos em blocos](estados-por-comando.md#vínculos-e-conteúdo-em-blocos) |
| `ies bloco anotar`, `ies bloco assinar`, `ies bloco incluir`, `ies bloco retirar` | A presença do documento ou processo e as assinaturas/anotações anteriores determinam a próxima ação. A releitura confere a linha e os demais itens. [Conteúdo em blocos](estados-por-comando.md#vínculos-e-conteúdo-em-blocos) |
| `ies bloco disponibilizar`, `ies bloco cancelar-disponibilizacao`, `ies bloco devolver`, `ies bloco concluir`, `ies bloco reabrir`, `ies bloco excluir` | A situação do bloco e as filas das unidades destinatárias têm estados próprios. A escrita precisa comprovar a transição adequada para o alvo. [Transições de blocos](estados-do-ies.md#evidência-que-fecha-a-transição) |
| `ies grupo-envio`, `ies grupo-envio listar`, `ies grupo-envio obter`, `ies grupo-envio criar`, `ies grupo-envio alterar`, `ies grupo-envio excluir` | A leitura resolve a identidade entre páginas. As escritas conferem membros e o catálogo relido. [Grupos de envio](estados-dos-catalogos-e-do-acervo.md#alterações-em-grupos-e-marcadores) |
| `ies grupo-bloco`, `ies grupo-bloco criar`, `ies grupo-bloco alterar`, `ies grupo-bloco excluir` | A oferta de cadastro e a lista integral sustentam a criação, alteração ou exclusão da identidade correta. [Grupos de bloco](estados-dos-catalogos-e-do-acervo.md#alterações-em-grupos-e-marcadores) |
| `ies grupo-email`, `ies grupo-email obter`, `ies grupo-email criar`, `ies grupo-email alterar`, `ies grupo-email excluir` | A identidade, o nome e os membros pertencem ao cadastro do grupo. A escrita confirma o efeito no catálogo relido. [Grupos de e-mail](estados-dos-catalogos-e-do-acervo.md#alterações-em-grupos-e-marcadores) |
| `ies grupo-contato`, `ies grupo-contato obter`, `ies grupo-contato criar`, `ies grupo-contato alterar`, `ies grupo-contato excluir` | A leitura do grupo confirma sua identidade e seus contatos. A releitura compara a linha correspondente e a preservação dos demais grupos na exclusão. [Grupos de contatos](estados-dos-catalogos-e-do-acervo.md#alterações-em-grupos-e-marcadores) |
| `ies grupo-acompanhamento`, `ies grupo-acompanhamento criar`, `ies grupo-acompanhamento alterar`, `ies grupo-acompanhamento excluir` | O catálogo relido comprova a identidade criada, alterada ou removida. [Grupos de acompanhamento](estados-dos-catalogos-e-do-acervo.md#alterações-em-grupos-e-marcadores) |
| `ies favorito`, `ies favorito listar`, `ies favorito alterar`, `ies favorito excluir`, `ies grupo-favorito`, `ies grupo-favorito listar`, `ies grupo-favorito criar`, `ies grupo-favorito alterar`, `ies grupo-favorito excluir` | Catálogos paginados e alteração cadastral conferem ID, descrição, grupo e remoção pela releitura. [Favoritos](../../contracts/cli/favorito-listar.md) · [Grupos](../../contracts/cli/grupo-favorito-listar.md) |
| `ies marcador`, `ies marcador listar`, `ies marcador criar`, `ies marcador alterar`, `ies marcador desativar`, `ies marcador reativar`, `ies marcador excluir` | A lista distingue itens ativos e inativos. A mudança confirma o estado do mesmo ID ou sua remoção. [Marcadores](estados-dos-catalogos-e-do-acervo.md#alterações-em-grupos-e-marcadores) |
| `ies marcador listar-processos` | O filtro e a página observados são estados da sessão. O fluxo relê o filtro restaurado antes de publicar o resultado. [Filtro por marcador](../../contracts/cli/marcador-listar-processos.md) |
| `ies texto-padrao`, `ies texto-padrao obter`, `ies texto-padrao criar`, `ies texto-padrao alterar`, `ies texto-padrao excluir` | A oferta vincula o texto à unidade. A releitura comprova a identidade, o conteúdo alterado ou a remoção no catálogo. [Textos padrão](estados-dos-catalogos-e-do-acervo.md#consultas-auxiliares) |
