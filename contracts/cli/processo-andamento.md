---
type: CommandContract
title: Registro de andamento no processo
operation: processo.andamento
command: ies processo andamento NUP --texto T [--confirmar]
effect: write-process-history
implementation: partial
---

# Registrar andamento no processo (#259)

O comando segue somente o link Web de Atualizar Andamento na barra do nó PROCESSO. A identidade do processo é opaca; URL assinada, cookie e segredo não aparecem na saída.

## Prévia e recusas

NUP e texto são validados antes de consultar a sessão. Texto sem conteúdo ou acima de 500 caracteres é recusado (saída 2, sem rede). O limite conta o texto integral, incluindo espaços e quebras de linha; o formulário e o resultado preservam o texto recebido. A leitura do processo obtém o histórico anterior e a barra, que deve oferecer a ação procedimento_atualizar_andamento. A tela deve publicar exatamente um formulário frmAtividadeListar com controles hdnIdAtividade, hdnIdProtocolo igual ao processo, txaDescricao e sbmSalvar. Campos de usuário imprevistos são recusados. Sem --confirmar, deriva o formulário mas não faz POST.

## Escrita e verificação

**`--confirmar` aprovado em treinamento (UnB, 10/11/2026) e liberado também em produção** ([relatório](../../docs/validacao-live/2026-11-10-processo-relacionar-andamento-unb.md)). Com --confirmar, envia um único POST no charset e action observados, sem seguir 302 e nunca repetir. Resposta esperada: 302 para procedimento_consultar_historico do mesmo processo. O 302 não prova escrita. Quando a abertura publica o link do histórico para o processo e a unidade conferidos, usa o mesmo endereço para consultar o histórico novamente. Também pode consultar um endereço válido do índice da mesma instalação, sessão, unidade e processo. Sem link elegível, segue a releitura normal do processo. Em ambos os caminhos exige a mesma visão, total_declarado acrescido de um, primeiro item com o texto normalizado por espaços e demais linhas antigas deslocadas em uma posição. A regra vale quando o texto já existia. Sem essa prova, saída 1 (nao_confirmado_no_andamento); não repetir sem conferência.

## Orçamento

Abertura do processo e histórico (variável conforme índice), mais 1 GET do formulário; com --confirmar soma 1 POST e, quando elegível, 1 GET direto ao histórico publicado e validado. CLI com índice desligado: 5 na prévia e 7 na confirmação quando a abertura publica o link elegível, ante 10 na medição anterior. A/B com índice habilitado: a trilha anterior era 5/4/6 (frio, prévia aquecida, confirmação). Depois de uma prévia validar formulário e escopo, a ação fica guardada na mesma instalação, geração, unidade e ID; a repetição mede 5/3/5. O caminho curto ainda lê trabalho e sigla, confere que a árvore servida é a oferta publicada, relê o histórico antes e obtém formulário fresco; só pula o GET da árvore. A confirmação mantém POST único e releitura independente do histórico. Oferta ausente ou divergente usa a abertura normal; unidade explícita continua conferida na tela de trabalho. Sem consulta a marcadores ou propriedades. O comando informa as requisições realizadas na prévia e no sucesso. No JSON, `total_depois` só existe depois da releitura confirmada e `resposta_inesperada` só quando o POST não devolveu o 302 esperado e a releitura comprovou o registro; a prévia omite as duas chaves, sem `null`.

## Evidência

[Cassette UnB](../../cassettes/unb/processo-andamento-registrar-unb--111df7e25e1e.md), [cassette GO](../../cassettes/go/processo-andamento-registrar-go--3d46a9421f08.md), [observação](../../docs/como-o-sei-funciona/registro-de-andamento.md), [decisão](../../docs/decisoes/processo-andamento.md).

**BDD-259-01:** teste `tests/aies_andamento_cli.rs` executa o binário `ies` real por HTTPS loopback contra o anti-IES e SQLite efêmero, com índice desligado; exige a prévia com o texto original e confirma em releitura independente do SQLite que o histórico permaneceu intacto. É **PASS sintético**, sem POST. Inspeção via GitHub Actions verificou SHA-1/SHA-256 e estrutura dos cards UnB/GO (50 interações); isso **não constitui** confronto semântico independente, replay da CLI nem validação live. **BDD-259-02:** teste `tests/aies_andamento_cli.rs` exercita duas execuções da CLI real sobre HTTPS local e SQLite compartilhado, com índice desligado na escrita: `--confirmar` envia um único POST, acrescenta um andamento e preserva os anteriores; a segunda CLI consulta `ies processo NUP --andamentos-completos` para conferir o registro. Prova **sintética**, sem confronto semântico independente com cassettes. **BDD-259-03:** o teste `tests/aies_andamento_cli.rs` mantém o POST único já persistido no SQLite e simula HTTP 503 somente na primeira leitura posterior; a CLI deve sair com código 1 e `ErroRegistrarAndamento::NaoConfirmado { causa: Releitura(..), .. }`; não se repete `--confirmar`, e o histórico deve ser consultado. Uma segunda CLI independente verifica o resíduo no mesmo SQLite, sem nova escrita. É hipótese **sintética**, não um 503 observado na cassette ou no SEI. Confronto semântico com cassettes e treinamento externo: NOT_RUN nesta fatia.

## Recusas tipadas próprias

| Erro (stderr) | Quando ocorre |
| --- | --- |
| `ErroRegistrarAndamento::AcaoNaoOferecida` | Recusa nomeada na operação de andamento; o erro sai no stderr. |
| `ErroAndamentoNaBarra::Barra(ErroBarraDoProcesso::BarraDoProcessoForaDaFormaObservada)` | Recusa nomeada na operação de andamento; o erro sai no stderr. |
| `ErroTela::CampoInesperado` | Recusa nomeada na operação de andamento; o erro sai no stderr. |
| `ErroRegistrarAndamento::CharsetNaoSuportado` | Recusa nomeada na operação de andamento; o erro sai no stderr. |
| `ErroTela::ControleAusenteOuDuplicado` | Recusa nomeada na operação de andamento; o erro sai no stderr. |
| `ErroRegistrarAndamento::NaoConfirmado` | Recusa nomeada na operação de andamento; o erro sai no stderr. |
| `ErroAndamentoNaBarra::OutroProcesso` | Recusa nomeada na operação de andamento; o erro sai no stderr. |
| `ErroAndamentoNaBarra::EnderecoDeAtualizarAndamentoNaoReconhecido` | Recusa nomeada na operação de andamento; o erro sai no stderr. |
| `ErroTela::FormularioAusenteOuDuplicado` | Recusa nomeada na operação de andamento; o erro sai no stderr. |
| `ErroTela::ProtocoloDiferente` | Recusa nomeada na operação de andamento; o erro sai no stderr. |
| `ErroRegistrarAndamento::HistoricoNaoPublicado` | Recusa nomeada na operação de andamento; o erro sai no stderr. |
| `ErroAndamentoNaBarra::LinksDeAtualizarAndamentoRepetidos` | Recusa nomeada na operação de andamento; o erro sai no stderr. |
| `ErroRegistrarAndamento::Tela(SessaoEncerrada(..))` | Recusa nomeada na operação de andamento; o erro sai no stderr. |
| `ErroRegistrarAndamento::Tela` | Recusa nomeada na operação de andamento; o erro sai no stderr. |
| `ErroRegistrarAndamento::UnidadeNaoPublicada` | Recusa nomeada na operação de andamento; o erro sai no stderr. |
| erro do clap (saída 2) | Texto vazio ou com mais de 500 caracteres. |
