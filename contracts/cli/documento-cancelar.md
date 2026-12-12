---
type: CommandContract
title: Cancelar documento pela barra Web, com prévia e verificação da árvore
operation: documento.cancelar
command: ies documento cancelar DOC --motivo TEXTO [--confirmar]
effect: write-document-cancellation
implementation: complete
---

# `ies documento cancelar DOC --motivo TEXTO [--confirmar]` (Refs #273)

Cancela irreversivelmente um documento por sua ação **publicada na barra do nó** `DOCUMENTO`. Só a interface Web do SEI, sem inventar URL, sem executar JavaScript e sem REST. A CLI nunca altera o estado sem `--confirmar`. Validado ao vivo em 12/12/2026 nas seis instalações de treinamento acessíveis (`pen1`, `pen2`, `pen3`, `pen4`, `ufrj`, `go`; `unb` em `NOT_RUN` por timeout externo) e liberado também para uso em produção mediante prévia e verificação por leitura.

## Contrato de entrada

- `DOC` é o número SEI validado como em `ies documento DOC`. `--processo NUP` opcional usa a mesma abertura até a árvore, sem GET do conteúdo.
- `--motivo TEXTO` é obrigatório e segue sem alteração para o formulário, incluindo espaços e quebras de linha. O charset da tela determina a codificação; um valor não representável é recusado pelo codificador antes do POST. A CLI não impõe `trim`, conteúdo mínimo ou Latin-1 fixo.
- `--confirmar` opcional. Sem ele há apenas prévia; com ele executa **um POST** e jamais retry.
- `--json` e `--unidade` seguem as opções globais.

## Ação e formulário

1. Abre o documento até a árvore, confere NUP, id e número SEI. Exige `natureza.cancelado == false`. Se já cancelado, recusa sem abrir a tela. Cancelamento com uma só marca já é recusado pela leitura da árvore (`ErroArvore`), antes de qualquer escrita.
2. Da única barra `Nos[i].acoes` **desse documento** obtém a única âncora cujo href traz `acao=documento_cancelar`; ausência recusa `ErroCancelar::CancelamentoNaoOferecido`. Confere o endereço relativo contra a instalação, `id_procedimento`, `id_documento` e `infra_hash` único (64 hex). Duplicata, outro documento ou URL suspeita são recusados.
3. Faz GET da tela publicada; 302 não é seguido. Confere `form#frmDocumentoCancelar`, `method=post`, `action` do mesmo processo e documento, um `textarea name=txaMotivo` habilitado, o oculto `hdnInfraTipoPagina` e único `button type=submit name=sbmSalvar`. Não aceita campos enviáveis adicionais.
4. Deriva a submissão pelo primitivo compartilhado `formulario_web`, com `EfeitoAvaliado::AlteraEstadoDoProcesso { CancelamentoDoDocumento }`, `txaMotivo` e o botão `sbmSalvar`; `charset` da tela.
5. **Prévia** publica identidade, motivo, `confirmado:false`, `alterado:false` e contagem, sem POST. **Confirmação** faz um único POST. A resposta esperada é 302 sem seguir para `arvore_visualizar` do mesmo processo/documento, com `atualizar_arvore=1`. Mesmo 5xx, login, rede ou 302 inesperado **não** autorizam retry.
6. Após chamar o transporte, a CLI relê a árvore. A confirmação exige o ícone `documento_cancelado` e a dica `Documento Cancelado: <motivo>` com o motivo solicitado. Se o SEI recusar explicitamente o POST, `CancelamentoRecusadoPeloSei` conserva a recusa e a verificação, mesmo quando a árvore mostra o efeito esperado.

## Contagem de requisições

A prévia soma o GET do formulário à abertura. A confirmação faz um POST e relê a árvore para conferir o motivo. Sem índice, a bancada de pesquisa rápida mede 5 na prévia e 7 na confirmação quando a abertura publica o endereço da árvore. Com `--unidade` explícita, a confirmação faz 8 para reconferir também a tela de trabalho. Cada requisição conta, inclusive em falha. O IES envia o POST uma única vez.

## Saída

Sem unidade publicada (nem pela árvore nem por `--unidade`), a escrita não
é montada: falha com `UnidadeNaoPublicada`, saída 1, nada enviado.
Prévia e sucesso: `numero`, `id_documento`, `processo` (`nup`, `id`), `unidade` (sempre texto), `motivo`, `origem:"web"`, `confirmado`, `alterado`, `requisicoes`, `reconciliado_por_leitura`. Em falha: saída 1, stdout vazio e `Error: <ErroCancelar::…>` em stderr. `CancelamentoRecusadoPeloSei` conserva a validação em `causa` e a verificação em `verificacao`. Os demais erros após o POST mantêm `falha_do_envio` quando disponível. Nenhum cookie, URL assinada ou `infra_hash` aparece.

## Subcódigos específicos

| Erro (stderr) | Fato |
| --- | --- |
| `ErroCancelar::UnidadeNaoPublicada` | Nenhuma unidade publicada para a escrita; nada é enviado |
| `ErroLinkCancelar::BarraForaDaForma` | Recusa tipada na leitura, validação, envio ou verificação conforme o estágio |
| `ErroLinkCancelar::LinksRepetidos` | Recusa tipada na leitura, validação, envio ou verificação conforme o estágio |
| `ErroLinkCancelar::EnderecoNaoReconhecido` | Recusa tipada na leitura, validação, envio ou verificação conforme o estágio |
| `ErroLinkCancelar::EnderecoDeOutroDocumento` | Recusa tipada na leitura, validação, envio ou verificação conforme o estágio |
| `ErroCancelar::CancelamentoNaoOferecido` | Recusa tipada na leitura, validação, envio ou verificação conforme o estágio |
| `DocumentoJaCancelado` | Recusa tipada na leitura, validação, envio ou verificação conforme o estágio |
| `ErroCancelar::TelaRedirecionada` | Recusa tipada na leitura, validação, envio ou verificação conforme o estágio |
| `ErroCancelar::CharsetNaoSuportado` | Recusa tipada na leitura, validação, envio ou verificação conforme o estágio |
| `ErroCancelar::FormularioDeOutroDocumento` | Recusa tipada na leitura, validação, envio ou verificação conforme o estágio |
| `ErroCancelar::MotivoNaoPublicadoNaTela` | Recusa tipada na leitura, validação, envio ou verificação conforme o estágio |
| `FalhaDoCancelamento::RedirecionamentoNaoReconhecido` | Recusa tipada na leitura, validação, envio ou verificação conforme o estágio |
| `FalhaDoCancelamento::RespostaSemRedirecionamento` | Recusa tipada na leitura, validação, envio ou verificação conforme o estágio |
| `ErroCancelar::CancelamentoRecusadoPeloSei` | Validação explícita do SEI, com o resultado da releitura |
| `CancelamentoNaoAplicado` | Recusa tipada na leitura, validação, envio ou verificação conforme o estágio |
| `ErroCancelar::NaoConfirmado` | Recusa tipada na leitura, validação, envio ou verificação conforme o estágio |

A tela de login, o transporte, o primitivo de formulário e a validação de DOC/NUP mantêm os subcódigos desse contrato.

### Motivo como texto opaco

O pedido recebe `&str`. A ausência do argumento é erro de uso; o conteúdo fornecido não cria um erro local de motivo. A representabilidade usa a falha tipada do formulário para o campo `txaMotivo`, conforme a codificação da tela. Prévia e resultado preservam o texto solicitado; a reconciliação continua exigindo o motivo publicado pela árvore.

## Evidências e lacunas

- Observações de referência: Todos @323eb01 `src/todos/cancelamento.py` e `tests/test_documento_mover_cancelar_010.py`; acervo de GO (SEI 5.0, 2026-10-19), UFRJ 4.1.5 e PEN3. UnB 4.0.9 não publicou a ação com o usuário de treinamento observado.
- Testes sintéticos da barra em `src/documento_cancelar.rs` e sequências de requisição em `src/documento_cancelar/tests_fluxo.rs`.
- [Replay do acervo de Goiás e UFRJ](../../src/documento_cancelar/acervo.rs) para o formulário e o redirecionamento.
- Ensaio live completo (prévia, `--confirmar`, `reconciliado_por_leitura: true` e releitura independente): **PASS** em 12/12/2026 nas seis instalações alcançáveis (`pen1`, `pen2`, `pen3`, `pen4`, `ufrj`, `go`; `unb` em `NOT_RUN` por timeout externo; [relatório](../../docs/validacao-live/2026-12-12-avanco-treinamento-capacidades.md)).
