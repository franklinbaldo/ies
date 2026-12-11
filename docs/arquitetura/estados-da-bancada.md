---
type: Guide
title: Estados da bancada do IES
description: Evidência observada e efeitos reproduzidos pelo anti-IES e pelo iesei
---

# Estados da bancada do IES

O anti-IES recebe a requisição e o iesei guarda o estado em SQLite por
instalação e cenário. Use este mapa para escolher quais dados semear e
quais mudanças verificar no ensaio. A [matriz de
capacidades](../matriz-derivacao-cli.md) registra a evidência de
treinamento e replay de cada operação.

| Fluxo | Mudança ou decisão sobre o estado | Evidência |
| --- | --- | --- |
| Acesso à sessão | O cenário pode registrar identidade e recusa de sessão. Uma recusa explícita impede o despacho das rotas protegidas. O acesso à versão do documento tem controle próprio. | [Sessão](../../crates/iesei/src/acesso_sessao.rs) · [Despacho](../../crates/anti-ies/src/rotas/sessao.rs) · [Acesso à versão](../../crates/iesei/src/acesso_versao.rs) |
| Revalidação de acesso ao processo | O cenário registra revalidação exigida, recusada ou realizada por processo. Um POST com o campo de senha preenchido pode levar ao estado realizado. A recusa configurada pelo cenário impede a mudança. A bancada verifica a presença do campo e descarta seu valor. Esse ensaio cobre a transição simulada. | [Estado no iesei](../../crates/iesei/src/validacao_acesso.rs) · [Formulário e resposta sintéticos](../../crates/anti-ies/src/validacao_acesso.rs) |
| Cobertura do Controle | A visão resumida separa recebidos de gerados. Cada tabela pode estar sem observação ou ter dados observados, inclusive uma página vazia. A coerência da faixa decide se a observação pode ser servida. | [Observação e cobertura](../../crates/iesei/src/observacao.rs) · [Persistência do Controle](../../crates/iesei/src/banco_cassettes.rs) |
| Pesquisa avançada | O escopo identifica a observação e os filtros oferecidos. Sugestões e páginas são observações consultadas separadamente. A bancada precisa ter a combinação pedida para servir a página observada. | [Pesquisa avançada](../../crates/iesei/src/pesquisa_avancada.rs) |
| Tramitação | O processo tem uma unidade de origem e um conjunto de unidades nas quais está aberto. Uma tramitação bem-sucedida registra o destino e pode encerrar a abertura na origem ou limpar a anotação. | [Processo simulado e envio](../../crates/iesei/src/processos.rs) |
| Conclusão, reabertura e sobrestamento | Concluir e reabrir operam sobre a abertura na unidade. A retomada do sobrestamento consulta e modifica o registro correspondente ao processo e à unidade. | [Conclusão e reabertura](../../crates/iesei/src/conclusoes.rs) · [Sobrestamento](../../crates/iesei/src/sobrestamentos.rs) |
| Exclusão de processo | O despacho consulta se o identificador corresponde a um processo excluído antes de servir a rota. Uma consulta posterior pode provar a exclusão mesmo após a remoção dos dados ativos. | [Registro de exclusão](../../crates/iesei/src/processo_excluido.rs) · [Despacho](../../crates/anti-ies/src/rotas.rs) |
| Relacionamento e anexação | A lista de relações depende de uma observação do contexto. A mudança pode criar ou retirar um vínculo. A anexação tem seu próprio registro e sua própria lista do processo principal. | [Relacionamento](../../crates/iesei/src/relacionamentos.rs) · [Anexação](../../crates/iesei/src/anexacoes.rs) |
| Upload e cadastro externo | O upload temporário e o cadastro são estados separados. O cadastro exige recibo com conteúdo recuperável, tamanho compatível com o tipo e abertura na unidade do processo quando há estado de tramitação; confere a abertura na transação antes de reservar ID. Recusa mantém recibo e sequência intactos. Cenários legados sem estado de tramitação seguem aceitos. Regra da bancada sintética, sem afirmar paridade com o SEI. | [PDF externo](../../crates/iesei/src/pdf_externo.rs) · [Abertura do processo](../../crates/iesei/src/documentos_simulados.rs) |
| Editor e versões | A oferta indica se o documento é editável. A publicação compara a versão base, o conteúdo anterior, as seções e a confirmação das assinaturas. Uma revisão aceita fica disponível para a releitura. | [Editor](../../crates/iesei/src/editor_documento.rs) · [Histórico de versões](../../crates/iesei/src/documento_versoes.rs) |
| Movimentação de documento | A aparição do documento no destino e a indicação de saída da origem têm a mesma identidade documental. A releitura consulta a projeção de cada processo. | [Movimento](../../crates/iesei/src/documento_movimento.rs) · [Resposta do anti-IES](../../crates/anti-ies/src/documento_mover.rs) |
| Ciência de processo ou documento | Cada alvo passa de pendente a registrado. As duas escritas reservam a atividade no mesmo espaço de identidades por instalação e cenário. O ID identifica a ciência na releitura. | [Alocação](../../crates/iesei/src/ciencia_atividade.rs) · [Ciência documental](../../crates/iesei/src/ciencia_documental.rs) · [Ciência processual](../../crates/iesei/src/ciencia_processo.rs) |
| Publicação e acesso externo | O agendamento aceita somente data civil gregoriana válida (`DD/MM/AAAA`); data impossível é recusada antes de reservar o próximo ID ou alterar o SQLite. O cancelamento opera sobre a linha agendada. A autorização de acesso tem outra identidade, ciclo e consulta de cancelamento. | [Publicação](../../crates/iesei/src/publicacao_documento.rs) · [Acesso externo](../../crates/iesei/src/processo_acessos_externos.rs) |
| Blocos | O estado mostrado da lista e os vínculos com unidades destinatárias são persistidos separadamente. As rotas projetam a fila e as ações disponíveis a partir desses registros. | [Listas](../../crates/iesei/src/blocos.rs) · [Vínculos e destinos](../../crates/iesei/src/blocos/vinculo.rs) |
| Preferências e organização | A configuração de colunas, o catálogo de marcadores e o ponto de controle têm registros próprios. A projeção usa os registros correspondentes ao cenário e à operação. | [Colunas](../../crates/iesei/src/colunas_detalhe.rs) · [Catálogo de marcadores](../../crates/iesei/src/catalogo_marcadores.rs) · [Pontos de controle](../../crates/iesei/src/pontos_de_controle.rs) |
| Atribuição | A atribuição e sua remoção agem sobre o processo e a unidade aberta. Um menu observado pode estar vazio. A ausência de observação tem tratamento próprio. | [Atribuições](../../crates/iesei/src/atribuicoes.rs) |
| Comentários | A gravação insere o comentário e atualiza o total quando a observação da lista é completa. Uma página parcial não autoriza a transição. | [Comentários](../../crates/iesei/src/comentarios.rs) |
| Marcadores no processo | O catálogo pertence à unidade. A associação pertence ao processo. A atribuição exige a opção no catálogo integral da unidade e grava o vínculo na mesma transação da conferência. | [Catálogo](../../crates/iesei/src/catalogo_marcadores.rs) · [Associações](../../crates/iesei/src/marcadores.rs) |
| Prazo do processo | A leitura distingue observação ausente, sem prazo, data, dias e prazo concluído. Datas usam `DD/MM/AAAA` gregoriano e POST inválido é recusado sem mudança. A rota que define prazo aceita data ou dias. O estado concluído pode ser servido a partir da observação disponível. | [Persistência](../../crates/iesei/src/prazos.rs) · [Rota](../../crates/anti-ies/src/prazo_processo.rs) |
| Acompanhamento especial | A inclusão reserva um ID crescente na mesma transação que grava o vínculo. Retirar apaga o vínculo e conserva o contador. A migração inicia o contador pelo maior ID existente no cenário. | [Persistência](../../crates/iesei/src/acompanhamentos.rs) · [Migração](../../crates/iesei/migrations/0092_sequencia_acompanhamentos.sql) |
| Assinaturas externas | A oferta, a autorização e o cancelamento pertencem ao documento e à unidade. Cancelar exige uma autorização ativa. | [Assinaturas externas](../../crates/iesei/src/assinaturas_externas.rs) |

O código HTTP do anti-IES carrega um estado de resposta, que pode indicar
dados insuficientes, ação indisponível ou recusa. Em uma escrita, o
roteiro da CLI confere separadamente o aceite e a evidência que a
releitura deve mostrar. Consulte o contrato da operação para comparar
esse roteiro com o SEI observado. [Estados HTTP](../../crates/anti-ies/src/lib.rs)
· [Escritas e efeito incerto](../erros-tipados/escritas.md)
