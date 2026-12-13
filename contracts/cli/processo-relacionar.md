---
type: CommandContract
title: Relacionar e desfazer relações de processos
operation: processo.relacionar
command: ies processo relacionar NUP [--com NUP [--remover] [--confirmar]]
effect: read-or-write-process-state
implementation: partial
---

# Relacionar processos (#258)

Omitindo `--com`, `ies processo relacionar NUP` lista os processos
relacionados publicados na tabela `Lista de Processos Relacionados` sem
executar POST (saída JSON com `nup`, `id_procedimento`, `relacionados`,
`total`, `origem:"web"` e `requisicoes`). `--remover` e `--confirmar`
exigem `--com`.

Com `--com NUP`, execute o comando sem `--confirmar` para ver a prévia. Se a
prévia indicar uma mudança, repita o comando com `--confirmar`. Adição
e remoção estão disponíveis nas instalações compatíveis, conforme o
[ensaio em treinamento](../../docs/validacao-live/2026-11-10-cobertura-7-instalacoes.md#relacionar-a-com-b-depois-desfazer)
e a [política de origem da escrita](../../src/origem_de_treinamento.rs).
As bancadas anti-IES também exercitam a CLI via TLS local.

Uma relação que já está no estado pedido retorna `sem_efeito` sem
escrita. O aceite do POST
mutador deve ser explícito e a leitura independente precisa comprovar
o estado pretendido; caso contrário, saída 1, sem repetição.

Abertura com a unidade da sessão exigida: a barra do nó PROCESSO fornece
procedimento_relacionar como URL assinada. GET da tela de relacionamentos,
um formulário frmProcedimentoListarRelacionamentos e uma tabela com summary
Lista de Processos Relacionados. Só os links das linhas da tabela comprovam
vínculos. Uma linha repetida ou tabela repetida é recusa. Na PEN1, a lista
vazia pode vir sem tabela: nesse caso, apenas o formulário único com
`txtProtocolo` e `hdnIdProtocolo` únicos permite a prévia; não prova
qualquer vínculo existente.

**Prévia de adicionar:** a consulta AJAX protocolo_RI1023 declarada na tela
recebe idProcedimento com o destino informado. O XML deve publicar
IdProcedimento decimal e ProtocoloProcedimentoFormatado, ambos únicos.
Não relaciona consigo mesmo. Se a própria tabela já trouxer o NUP
pedido em uma única linha, o IES publica o id e `sem_efeito: true`
diretamente: **abertura + 1 GET da tela, zero POST**, sem pedir o
complementar AJAX. Duas linhas com o mesmo NUP são ambíguas e recusadas
sem POST. Só para destino ainda não relacionado, a consulta AJAX
identifica o id: **abertura + 1 GET da tela + 1 POST de consulta
(leitura lógica)**. Quando a resposta publica `NomeTipoProcedimento`,
a prévia também mostra o tipo do processo de destino (modo humano e
campo JSON `tipo_destino`); sua ausência é `null`, não ausência de tipo.
A resposta complementar é XML (application/xml
ou text/xml), não HTML; o IES verifica o id e o NUP retornados.
A sequência completa de letras e dígitos do NUP identificado precisa
corresponder à solicitada, ignorando caixa e pontuação. Um destino
divergente é recusado antes de qualquer escrita.

Ao localizar um vínculo já publicado, inclusive para remover, o NUP
informado pode vir sem pontuação: primeiro prevalece texto exato sem
distinguir caixa; na ausência dele, comparam-se letras e dígitos
na ordem, como em Todos @323eb01. Dois equivalentes sem texto exato
são ambíguos e recusados. Uma solicitação para relacionar o próprio
processo também é recusada antes do AJAX. Protocolos alfanuméricos
não são reduzidos a seus dígitos. Nenhum desses casos escreve
relacionamento.

**Prévia de remover:** encontra linha pelo NUP informado e exige
acaoRemover('id'); na mesma linha. Sem relacionamento, sem_efeito true.
Orçamento: abertura + 1 GET da tela, sem POST.

**Adição:** o IES submete o formulário observado via botão
`sbmAdicionar`, com `txtProtocolo`, `txtIdentificacaoProtocolo` e
`hdnIdProtocolo` obtidos do XML de consulta. Antes do POST mutador, a CLI
confere se o identificador da origem no formulário é o do processo aberto.
Um único POST mutador
é seguido de uma GET independente, que deve localizar exatamente o id
e o NUP de destino na tabela. Aceita somente 302 de retorno à ação
`procedimento_relacionar`, com `resultado=1`; um HTTP 200 genérico,
403, transporte falho, 302 divergente ou vínculo ausente na releitura
resulta em `FalhaRelacionar::NaoConfirmado`, saída 1. Orçamento sintético a frio:
**4 GET + 1 POST de consulta + 1 POST modificador + 1 GET**.
O sinal 302 e os campos usados provêm da tela PEN1 e do oráculo Todos,
sem alegação de validação ao vivo nas demais instalações.

**Remoção:** um único POST com `hdnInfraItemId` do vínculo
identificado, action `procedimento_excluir_relacionamento` extraída do
`acaoRemover(id)` ativo e conferida pelo primitivo de formulário. O POST
precisa devolver 302 sem seguir o redirecionamento, para a própria tela
`procedimento_relacionar` com `resultado=1`; então uma GET independente
deve constatar a ausência do vínculo. Orçamento sintético a frio:
**4 GET + 1 POST mutador + 1 GET de verificação**. Se o envio falhar,
retornar 200 genérico, 302 inválido ou a releitura não comprovar a remoção,
o efeito é **incerto, saída 1, sem retry**, preservando o status HTTP quando
conhecido. Mesmo a ausência da linha depois de falha do POST não comprova
o nosso envio (possível alteração concorrente).

Campos de sucesso JSON: `nup`, `id_procedimento`, `destino`, `id_destino`
(null quando não observado), `tipo_destino` (null quando ausente),
`remover`, `confirmado`, `alterado`, `sem_efeito`, `origem: web` e
`requisicoes`. Os três indicadores decorrem de um único estado de domínio:
prévia, sem efeito ou confirmação conferida. Nunca expor URL, `infra_hash`,
cookie, senha ou argumento secreto. A saída 0 indica prévia, estado já
atendido ou confirmação. A saída 1 indica recusa ou escrita não
confirmada. O erro informa o motivo. A saída 2 indica uso inválido.

## Evidência

- Todos @323eb01: src/todos/processos.py::relacionar,
  tests/test_relacionar_010.py, tests/test_processo_relacionar_remover_010.py,
  tests/paginas_reais/procedimento_relacionar.html.
- Cassette PEN1 processo-relacionar-remover-pen1: 25 interações agregadas;
  replay completo IES NOT_RUN.
- Testes sintéticos src/processo_relacionar/tests.rs e tests_fluxo.rs.
- Handler de remoção: função `acaoRemover(id)` no script ativo, com campo,
  action e submit literais; não se infere a rota de comentário, template
  ou literal solto. A derivação e o POST único são testados offline em
  `src/processo_relacionar/tests_escrita.rs`.
- A [bancada anti-IES](../../tests/aies_relacionar_cli.rs) cobre prévia,
  adição, remoção e resposta sem aceite. Os [ensaios em sete instalações de
  treinamento](../../docs/validacao-live/2026-11-10-cobertura-7-instalacoes.md)
  registram a adição e a remoção em 10/11/2026.

## Subcódigos tipados da fatia

| Erro (stderr) | Condição observável ou regra |
| --- | --- |
| `FalhaRelacionar::LinkNaoPublicado` | A barra do processo não publica `procedimento_relacionar` |
| `ErroRelacionarNaBarra::LinksDeRelacionarRepetidosNaBarra` | Mais de um link de relacionar na barra do nó PROCESSO |
| `ErroRelacionarNaBarra::EnderecoDeRelacionarNaoReconhecido` | O link da barra não tem a forma observada de `procedimento_relacionar` |
| `ErroRelacionarNaBarra::EnderecoDeOutroProcesso` | O link da barra aponta para outro `id_procedimento` |
| `FalhaRelacionar::TelaRedirecionada` | O GET da tela de relacionamentos respondeu com redirecionamento |
| `RelacionamentoConsigoMesmo` | O destino informado é o próprio processo |
| `FalhaRelacionar::RemocaoNaoOferecida` | A linha do relacionamento existe, mas não traz `acaoRemover('id')` |
| `FalhaRelacionar::DestinoDaConsultaDivergente` | O XML identificou protocolo que não equivale ao pedido completo (letras e números) |
| `FalhaRelacionar::ConsultaNaoXml` | A consulta retornou resposta HTTP 200 com mídia diferente de XML |
| `FalhaRelacionar::AcaoExcluirRelacionamentoNaoDeclarada` | Handler `acaoRemover` não prova action única com campo e submit |
| `FalhaRelacionar::IdDaOrigemNaActionAusente` | Link de origem não oferece id para conferir a action |
| `FalhaRelacionar::ActionDeRemocaoDeOutroProcesso` | Script de remoção aponta para outro processo |
| `FalhaRelacionar::ActionDeInclusaoDeOutroProcesso` | A ação do formulário de inclusão não identifica unicamente o processo aberto |
| `NaoConfirmado` | POST mutador feito ou aceito, mas não comprovou causalmente o efeito; saída 1 |

Outros subcódigos já definidos pelo transporte, abertura e primitivo de
formulário conservam sua identidade. Recusas não autorizam retry.
