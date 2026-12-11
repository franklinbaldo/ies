---
type: Guide
title: Estados dos catálogos e do acervo do IES
description: Consultas auxiliares e verificação das fontes de replay
---

# Estados dos catálogos e do acervo do IES

## Consultas auxiliares

| Consulta | Transições e evidência | Referência |
| --- | --- | --- |
| Assunto e contato | A oferta de autocomplete pode ser reutilizada quando coincide com origem, geração da sessão, unidade e ação; sem oferta elegível, a CLI abre a pesquisa e consulta a oferta servida. Recusa da consulta ou HTTP 404/410 na oferta guardada invalida essa oferta e permite redescobrir. A saída distingue a lista vazia da falha de consulta, e o complemento acompanha a identidade da sugestão. Se a consulta encontra sessão expirada, a CLI aplica o relogin único das leituras e busca com a nova geração. Outras falhas são propagadas. | [Catálogos e cache](../../src/catalogo_buscar_cli.rs) · [Fluxo](../../src/pesquisa_web/fluxo.rs) · [Chave da oferta](../../src/colheita_do_controle/autocomplete.rs) |
| Base de conhecimento | A oferta guardada precisa permitir derivar um formulário no mesmo escopo. Se isso falhar, a CLI busca outra oferta no Controle. O aviso de busca vazia pode vir sem contador ou com total zero. Se houver contador positivo ou ilegível, a resposta é inválida. A abertura opcional de um artigo usa a linha correspondente da lista recebida. | [Consulta e abertura de artigo](../../src/base_conhecimento_cli.rs) |
| Texto padrão | A oferta guardada só é usada depois de conferir formulário, ação e unidade. O catálogo lido publica as ofertas de detalhe para consultas posteriores. | [Catálogo de textos](../../src/unidade_textos_padrao.rs) |
| Acervo e estatísticas da unidade | O formulário observado vincula a consulta ao período e à unidade. O acervo pode devolver total zero ou oferecer a lista. Quando há lista, cada página precisa conferir com o total e a posição observados até completar a leitura. | [Acervo da unidade](../../src/unidade_acervo/web.rs) |
| Acessos do usuário | Uma tabela com cabeçalho e legenda reconhecidos pode declarar zero linhas. Contagem divergente, linha inválida ou tabela ausente produzem erro na leitura fresca. Quando falha uma oferta guardada, a CLI pode redescobrir pelo Controle. | [Leitura dos acessos](../../src/usuario_acessos.rs) |
| Pesquisas salvas | Zero exige o contador do formulário e o aviso de ausência. Com resultados, o contador, a legenda e as linhas precisam concordar, e os IDs devem ser únicos. Uma oferta guardada que falha dá lugar à descoberta pelo Controle. | [Leitura das pesquisas salvas](../../src/pesquisas_salvas.rs) |
| Unidades do usuário | A tabela precisa estar sem filtros e conter a unidade ativa, marcada com o mesmo ID e sigla do Controle. A contagem e os IDs precisam conferir. A lista pode orientar uma troca posterior da unidade. | [Unidades oferecidas](../../src/unidade_trocar/listar.rs) |
| Tipos de processo | A lista curta pede outra leitura quando a tela oferece mostrar todos os tipos. Para listar, a tabela completa precisa ter ao menos uma opção, nomes preenchidos e IDs únicos. A criação exige uma escolha sem homônimo para o nome solicitado. | [Consulta](../../src/processo_criar/catalogo.rs) · [Lista de tipos](../../src/processo_criar/lista.rs) |

## Alterações em grupos e marcadores

| Catálogo | Estado e prova de efeito | Referência |
| --- | --- | --- |
| Grupos de envio | A prévia de exclusão registra o alvo e uma fotografia do catálogo. A confirmação verifica a fotografia antes de derivar a escrita. A alteração mantém a identidade do grupo e confere os membros pela leitura posterior. | [Exclusão](../../src/grupo_envio_cli/excluir.rs) · [Alteração](../../src/grupo_envio_cli/alterar.rs) |
| Grupos de bloco | A releitura compara o catálogo integral com a lista anterior. A criação sem aceite pode informar um único candidato. A alteração ou exclusão sem aceite conserva a causa e o resultado da comparação do ID e das demais linhas. | [Criação](../../contracts/cli/grupo-bloco-criar.md) · [Alteração](../../contracts/cli/grupo-bloco-alterar.md) · [Exclusão](../../contracts/cli/grupo-bloco-excluir.md) |
| Grupos de e-mail | Criar exige um ID que ainda não constava do catálogo. Alterar exige o ID do alvo. As duas escritas conferem a linha do catálogo e os dados e membros na leitura de detalhes. A exclusão compara ID, nome e descrição de cada linha restante. | [Criação e alteração](../../src/unidade_grupos_email/criacao.rs) · [Exclusão](../../src/unidade_grupos_email/exclusao.rs) |
| Grupos de contatos | A criação confere o ID aceito e os detalhes do registro novo. A alteração exige o aceite para o mesmo ID, o catálogo preservado e a nova descrição e o novo membro nos detalhes relidos. A exclusão exige a ausência do alvo e preserva os demais grupos. | [Criação](../../src/unidade_grupos_contatos/criacao.rs) · [Alteração](../../contracts/cli/grupo-contato-alterar.md) · [Exclusão](../../contracts/cli/grupo-contato-excluir.md) |
| Grupos de acompanhamento | Criar e alterar exigem a âncora com a identidade do grupo e, na mesma unidade, um catálogo completo com o ID aceito e o nome pedido. A exclusão exige que apenas a linha escolhida saia do catálogo. | [Criação e alteração](../../src/unidade_grupos_acompanhamento/criacao.rs) · [Exclusão](../../contracts/cli/grupo-acompanhamento-excluir.md) |
| Textos padrão | Criar e alterar confirmam nome e descrição no catálogo e comparam o HTML no detalhe do ID aceito. A exclusão compara ID, nome e descrição de cada linha restante. | [Criação e alteração](../../src/unidade_textos_padrao/criacao.rs) · [Exclusão](../../src/unidade_textos_padrao/exclusao.rs) |
| Marcadores da unidade | O nome, a cor, a descrição e o estado pertencem a um ID de catálogo. Uma alteração sem diferença pode terminar sem escrita. O catálogo relido comprova a alteração ou o novo estado antes do recibo. | [Alteração de marcador](../../contracts/cli/marcador-alterar.md) · [Mudança de estado](../../src/marcadores_unidade_cli/estado_confirmado.rs) |

Na alteração, mudança de estado e exclusão sintéticas de marcadores, o
erro após uma tentativa sem aceite conserva tanto a causa do POST quanto
o resultado da releitura. A conclusão exige o redirecionamento esperado
e a evidência no catálogo, com detalhe adicional na alteração.

Nas alterações de grupo de contatos, e-mail, acompanhamento e texto padrão,
a identidade conhecida permite reler o alvo após uma falha na tentativa de
envio. O erro conserva o resultado da releitura e a causa. A confirmação
exige o redirecionamento esperado e a evidência da operação.
Na exclusão desses mesmos itens, a releitura confere a saída do alvo e
a preservação do restante do catálogo. Uma falha de aceite mantém a
exclusão sem confirmação e conserva o resultado dessa comparação.

Na criação de grupos de contatos, e-mail, acompanhamento e textos padrão,
a releitura após um POST sem aceite pode encontrar um único ID novo com os
dados pedidos. A comparação exige preservar os itens anteriores. Para
contatos, e-mail e textos padrão, também exige conferir os detalhes.
O erro informa o ID como candidato, junto da causa do envio.

## Acervo de cassettes e replay

1. A coleta privada gera os dados que serão avaliados. Para entrar no
   acervo, uma gravação precisa passar pelo saneamento e ser vinculada a
   um card de evidência. [Ciclo de cassettes](../anti-ies/ciclo-cassettes.md)
2. No replay, o card identifica a instalação pública, o ZIP e o membro
   JSON. O leitor verifica o digest de ambos, o tamanho do membro, a
   versão do esquema, a marca de gravação completa e a instalação. ZIP
   ausente ou evidência inválida interrompe a preparação. [Conferência
   da cassette](../../src/cassette/conferencia.rs)
3. O replay classifica separadamente resposta lida, recusada ou fora do
   caso que o leitor verifica. A tabela agrega esses resultados por
   leitor e instalação. [Classificação e agregação](../../src/cassette/acervo.rs)

O estado do replay descreve a evidência que o teste conseguiu interpretar.
Para confirmar um efeito de escrita, confira também a transição exigida
no contrato da operação e o nível de validação na [matriz de
capacidades](../matriz-derivacao-cli.md).
