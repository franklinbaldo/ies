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

## Fluxos compartilhados

| Fluxo | Onde a transição acontece | Invariante a preservar |
| --- | --- | --- |
| Configuração e perfil | A configuração resolve os caminhos de origem, Controle, cookies, credenciais e índice antes de abrir a sessão. [Configuração](../../src/configuracao.rs) | Erro de configuração ocorre antes da operação. Um perfil tem arquivos próprios. |
| Login e renovação | A primeira leitura autentica ou retorna sessão encerrada. Sob o lock, a renovação distingue login desta invocação de geração já atualizada por outra. A leitura recomeça uma vez. [Renovação](../../src/sessao_login/relogin.rs) · [Contrato de sessão](../../contracts/cli/sessao-login.md) | Apenas sessão encerrada dispara renovação. Escritas e prévias de escrita ficam fora desse fluxo. |
| Troca de unidade | A troca valida a unidade oferecida e a unidade da resposta antes de gravar o Controle. As ofertas da unidade anterior continuam vinculadas ao escopo antigo. [Troca](../../src/unidade_trocar.rs) · [Escopo do índice](0003-indice-local-unidades.md) | A sigla e o identificador numérico precisam corresponder à ação solicitada. |
| Índice de navegação | Uma página publica um link. O índice o vincula à geração, à unidade e ao alvo. Uma resposta incompatível desmente a oferta e pode devolver a leitura à descoberta normal. [Colheita](../../src/colheita_do_controle.rs) · [Abertura](../../src/processo_obter/fluxo/links_guardados.rs) | Quando outro comando já substituiu a URL, esquecer a oferta antiga preserva a nova. |
| Continuação de pesquisa | O ID local recupera os critérios. Um cursor da geração e da página corretas permite paginar pelo formulário oferecido. Sem cursor válido, a busca pode reconstruir a página a partir dos critérios. [Continuação](../../src/pesquisa_web/continuacao.rs) · [Envio e redescoberta](../../src/pesquisa_web/fluxo/continuacao.rs) | O ID de busca e a oferta HTTP têm vidas distintas. A próxima página publicada precisa ter número e faixa conferidos. |
| Preparação e confirmação | A prévia descreve o efeito possível. A confirmação deriva um formulário fresco, envia uma vez e procura evidência independente do efeito. [Submissão observada](0002-submeter-formulario-observado.md) · [Erros de escrita](../erros-tipados/escritas.md) | Uma resposta HTTP reconhecida e o efeito comprovado são fatos separados. Quando o efeito fica incerto, o erro orienta a conferência antes de repetir. |
| Gravação de arquivos | Um temporário aberto recebe os bytes. A sincronização fecha o descritor e fixa o resultado. A publicação move ou vincula o arquivo completo ao destino. [Arquivo parcial](../../src/arquivo_privado/parcial.rs) | Depois de falhar na sincronização, toda tentativa de publicar aquele parcial conserva o erro. O descarte remove o temporário e preserva o destino anterior. |
| Download e extração | A leitura valida os cabeçalhos e o corpo, calcula o hash e, conforme o pedido, extrai metadados ou publica o arquivo. [Download](../../src/anexo_documento/fluxo.rs) · [Cache documental](../../src/cache_documento.rs) | O recibo descreve o artefato efetivamente lido. Um download interrompido fica sem publicação. |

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

Os fluxos compartilhados têm revisão inicial. As linhas de domínio são
pontos de partida para conferir as variantes por comando e por instalação.
