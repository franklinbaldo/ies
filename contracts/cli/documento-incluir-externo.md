---
type: CommandContract
title: Inclusão de documento externo — inspeção local e prévia Web antes da escrita
operation: documento.incluir-externo
command: ies documento incluir-externo --processo NUP --arquivo ARQUIVO --tipo TIPO [--formato nato-digital|digitalizado] [--tipo-conferencia CONFERENCIA] [--data DATA] [--numero-documento NUMERO] [--nome-na-arvore TEXTO] [--observacao TEXTO] [--nivel publico|restrito] [--hipotese-legal ID#NOME] [--consultar-sei | --confirmar]
effect: write-document-external
implementation: partial
---

# Incluir documento externo em processo — #332

A capacidade está **PARCIAL**. Por padrão, `ies documento incluir-externo --processo NUP --arquivo ARQUIVO --tipo TIPO` inspeciona apenas o arquivo local (sem sessão nem rede; para `.pdf`, exige cabeçalho `%PDF-`; para os demais formatos suportados como `.html`, `.txt`, imagens e planilhas, valida tamanho e nome antes da rede). `--consultar-sei` e `--confirmar` são mutuamente exclusivos (uso combinado sai com 2 via `clap`). Com `--consultar-sei`, a CLI consulta o processo, escolhe o cadastro externo, recarrega o tipo (POST com sinalizador **1**, que não cadastra documento) e apresenta a prévia da extensão em `arrExt`, dos tipos de conferência (`selTipoConferencia`) e do arquivo, sem upload. Quando `--formato digitalizado` é usado, exige `--tipo-conferencia` válido oferecido por `selTipoConferencia`. `--data`, `--numero-documento`, `--nome-na-arvore` e `--observacao` preenchem `txtDataElaboracao`, `txtNumero`, `txtNomeArvore` e `txaObservacoes` na submissão definitiva. Quando `--nivel restrito` é informado, confere `optRestrito` habilitado e consulta o AJAX `hipotese_legal_select_nome_base_legal` (exigindo `--hipotese-legal ID#NOME` exata em `--confirmar`). `--confirmar` envia o arquivo (upload temporário) e cadastra o documento, uma única vez cada, sem retry, e só declara sucesso depois de reler a árvore e achar o externo novo (`Anexo (NNNNNNN)` ou `Anexo <num> <arvore> (NNNNNNN)`, ícone `documento_pdf`/`documento_<ext>`). Efeito não comprovado sai 1 com `Error: TentativaNaoComprovada { upload_tentado, requisicoes }` e, em `Caused by:`, o `ErroIncluirExterno` detectado; não repita `--confirmar` sem conferir o processo. **Validado ao vivo em 12/12/2026** com `.html`/`.txt`, `--formato digitalizado`, `--data`, `--numero-documento`, `--nome-na-arvore` e `--observacao` em `pen1`, `ufrj` e `go` ([relatório](../../docs/validacao-live/2026-12-12-avanco-treinamento-prod.md)), além do ensaio anterior da UnB em 09/11/2026. Não há chave nem trava de ensaio; vale também em produção (`src/origem_de_treinamento.rs`).

No terminal, o recibo indica o número SEI relido na árvore e o comando para
reabrir o documento. Para conferir o conteúdo, baixe o PDF do SEI e compare
o SHA-256 com o do arquivo local exibido na inclusão individual.

## Lote de PDFs

A opção `--arquivo` pode ser repetida. Um único arquivo conserva a saída
anterior. Para mais de um, a inspeção é integral antes da sessão e a
prévia Web percorre todos os arquivos antes de apresentar o resultado.
A confirmação de lote tem autorização própria em `Escrita::DocumentoIncluirExternoLote`;
confere todos os cadastros antes do primeiro upload e reaproveita a
confirmação individual com foto fresca. Para na primeira falha, sem retry ou
rollback. Os itens confirmados conservam seus números SEI; o item interrompido
indica se houve tentativa de upload, e os restantes são explicitamente não
tentados. A falha sai 1, com stdout vazio (#695), resultado parcial JSON na
primeira linha `Error: LoteInterrompido: ...` do stderr e a causa original
encadeada. Saída JSON de lote: `escopo` é `inspecao_local_lote`,
`previa_web_lote` ou `confirmacao_web_lote`, com `itens` na ordem de entrada.
**Validado ao vivo em 05/12/2026** nas seis instalações alcançáveis de
treinamento (`pen1`, `pen2`, `pen3`, `pen4`, `ufrj`, `go`, com `unb` em
`NOT_RUN` por timeout externo; [relatório](../../docs/validacao-live/2026-12-05-promocao-escritas-6-instalacoes.md))
e habilitado também em produção.

## Contrato atual do núcleo local

- O NUP é validado pelo tipo `NumeroProcesso`. O tipo solicitado é texto opaco não vazio, sem caracteres de controle; não é declarado como existente no SEI.
- O arquivo tem nome UTF-8, sem `&#` (recusado pelo SEI observado), caracteres de controle ou marcadores direcionais Unicode (segurança da apresentação humana), e extensão `.pdf` sem distinção de caixa, é arquivo regular, não é link simbólico (inclusive ancestrais na política desta operação), não é vazio e começa com assinatura `%PDF-`. **A assinatura não comprova que o documento é um PDF estruturalmente íntegro**; o SEI continua responsável por aceitar o conteúdo.
- O SHA-256 e o tamanho são calculados lendo o arquivo em blocos, sem carregar inteiro em memória. O mesmo descritor é conferido depois da leitura: tamanho, data de modificação e, no Unix, ctime diferentes recusam a inspeção como `AlteradoDuranteLeitura`. Isso detecta alterações durante a leitura, **não garante imutabilidade futura nem resolve a troca concorrente de ancestrais por symlink**. O limite só é aplicado quando **observado no cadastro**; a inspeção da CLI ainda não inventa um teto de upload.
- Saída `--json` de sucesso: `escopo:"inspecao_local"`, `processo`, `tipo_solicitado`, `arquivo:{nome,tamanho_bytes,sha256}`, `cadastro_sei_observado:false`, `previa_remota:false`, `confirmado:false`, `requisicoes:0`, `escrita_remota:false`. O conteúdo do arquivo e credenciais jamais são publicados.
- NUP ou tipo fora do formato: erro do clap, saída 2. Arquivo recusado: saída 1, stdout vazio e `Error: <FalhaPdf::…>` em stderr. Nos dois casos, nenhum acesso à sessão ou à rede.

## Causas tipadas na inspeção local

As recusas preservam a identidade do erro Rust: o stderr traz o nome do erro
(`Error: Ausente`, `Error: AlteradoDuranteLeitura`…), sem código, mensagem
ou tabela paralela de nomes. O nome do erro é a classificação.

A família `FalhaPdf` distingue ausência, arquivo não regular, link
simbólico, arquivo vazio, extensão incorreta, nome não aceito, assinatura
incorreta, limite observado ultrapassado, alteração detectada durante o hash e falha de leitura. Arquivo não aceito sai 1.
Nenhuma delas abre sessão ou rede.

## Recibo temporário — núcleo offline da PR #380

A função Rust `documento_externo_incluir::recibo::interpretar_resposta` reconhece o recibo `nome_upload#nome#tipo#tamanho#data_hora#` observado no Todos/UnB e a recusa explícita `ERRO#motivo`. O formato tem seis campos, com o último vazio. Um recibo só é aceito quando HTTP 200, nome e tamanho conferem com o PDF esperado e não há campo ausente ou adicional. Resposta divergente, HTML genérico ou status inesperado vira `FalhaUpload::NaoConfirmado` e encerra o fluxo. Um recibo válido autoriza prosseguir ao cadastro.

## Preparação multipart offline — continuação da #380

O módulo `documento_externo_incluir::multipart` monta um único corpo
`multipart/form-data` para o campo `filArquivo`, com
`Content-Disposition`, `Content-Type: application/pdf`, delimitadores
e tamanho total **calculado antes do envio** (`Content-Length`).
A função recebe o charset da tela já observada (`Iso88591` ou `Utf8`),
codifica o nome sem substituir silenciosamente caracteres e transmite os
bytes do PDF a partir de um leitor, sem materializar todo o arquivo em memória.
Nome não representável no charset, fronteira inválida e tamanho que exceda
`u64` são erros tipados `FalhaMultipart`. Os testes conferem o corpo byte a
byte, nome acentuado nos dois charsets e o cálculo do comprimento.

## Transporte e recibo HTTP — bancada sintética da PR #380

O cliente HTTPS único agora aceita um POST com leitor de corpo e tamanho
conhecido. Ele usa a mesma conexão TLS/proxy dos demais comandos, envia
`Content-Length` explícito, transmite o PDF em fluxo e não repete a
requisição. O interpretador consome a resposta HTTP limitada do upload
temporário, decodifica o charset declarado e distingue recibo válido,
recusa explícita e escrita não confirmada, inclusive se o corpo for ilegível.

O cenário BDD no proxy local exercita, numa conexão única:
**Dado** PDF local e URL sintética de upload, **quando** o envio multipart
ocorre e o servidor devolve o recibo, **então** os bytes, tamanho,
`Content-Type` e recibo temporário são conferidos sem cadastro definitivo.
A URL e o cookie do teste são sintéticos. A bancada valida o transporte
e o recibo temporário. A confirmação de ponta a ponta está documentada
nos relatórios de treinamento acima.

## Estados da confirmação remota

Uma confirmação tem duas etapas que alteram estado. Primeiro a CLI
envia o upload temporário em `documento_upload_anexo` e valida o recibo.
Depois cadastra o documento em `documento_receber` com `hdnAnexos` e
relê a árvore para confirmar a inclusão. O fluxo envia cada escrita
uma vez. [Fluxo de confirmação](../../src/documento_externo_incluir/fluxo_confirmar.rs)

Quando o upload, o cadastro ou a releitura fica incerto, a CLI retorna
o erro tipado da etapa. Confira o processo antes de tentar outra
confirmação. Em uma variante observada, o anexo aparecia na tela de
alteração mesmo sem aparecer na árvore. [Todos #1246](https://github.com/franklinbaldo/todos/issues/1246)

**Evidência:** os testes sintéticos do núcleo estão em `src/documento_externo_incluir.rs`; live em treinamento: PASS em 09/11/2026 (ver o início deste contrato).

## Plano da linha de anexo pela tela servida — fatia #391

O núcleo Rust `documento_externo_incluir::anexo::ler_plano` lê as
declarações literais do script inline do cadastro. Reconhece
`new infraUpload('frmAnexos', URL)` no SEI 4, o terceiro argumento
booleano no SEI 5 e a ordem de `objTabelaAnexos.adicionar([...])`.
Elementos em `template`, scripts externos, chamadas ausentes ou
repetidas e campos desconhecidos ficam fora da derivação. O destino
relativo publicado fica privado no plano. O transporte só o usa
depois de conferir origem, sessão e processo.

Com um `ReciboUpload` válido, o plano monta a linha de `hdnAnexos`
para o cadastro. Usa a ordem e os literais da tela e o tamanho com o
arredondamento de duas casas de `infraFormatarTamanhoBytes`. Valores
com o separador `±` são recusados para preservar o número de colunas.

**BDD offline:** UnB SEI 4, PEN3 SEI 5 (terceiro argumento booleano), reordenação de colunas, coluna desconhecida, múltiplos uploads, `template` e recibo com separador.

## Cadastro recarregado e limite de PDF — fatia #394

O núcleo `documento_externo_incluir::cadastro::observar_cadastro` interpreta o formulário `frmDocumentoCadastro` **já recarregado** depois da escolha de `selSerie`. Confere a opção do tipo solicitado exatamente uma vez, selecionada e coerente com `hdnIdSerie`; exige os controles ocultos de sinalizador e anexos. Lê a extensão `pdf` e o teto em MiB da declaração literal `arrExt` publicada no script servido, sem executar JavaScript; o arquivo acima desse teto é recusado antes de eventual upload. Em seguida, deriva o plano `hdnAnexos` já implementado, com o destino assinado mantido privado.

**BDD sintético:** cadastro UnB SEI 4, terceiro argumento de upload no PEN3 SEI 5, tipo não selecionado, ausente ou duplicado, PDF acima do limite e extensão PDF não oferecida.

## Prévia Web somente leitura — continuação #394

**Dado** um processo aberto na unidade e o link de inclusão publicado na barra, **quando** executo `ies documento incluir-externo --processo NUP --arquivo PDF --tipo Anexo --consultar-sei`, **então** a CLI abre a lista, escolhe a alternativa `Externo` publicada pelo SEI 4 como link `documento_receber` ou pelo SEI 5 via `escolher(-1)`, lê o cadastro inicial, identifica `selSerie` e o recarrega com `hdnFlagDocumentoCadastro=1`. O retorno deve conter o mesmo tipo selecionado, limite de `pdf` e plano de upload observado, sem transmitir o arquivo. O POST de recarga é navegação de formulário, **não** cadastro definitivo. Sinalizador `2` na tela inicial recusa antes de enviar qualquer POST.

A saída `--json` acrescenta `escopo:"previa_web"`, `previa_remota:true`, `cadastro_sei_observado:true`, `id_tipo`, `unidade`, `limite_pdf_bytes`, `campos_oferecidos` (nomes dos controles visíveis/habilitados presentes no formulário, sem os valores), `arquivo` (nome/tamanho/SHA-256), `confirmado:false`, `escrita_remota:false` e contagem de requisições. Falha remota: saída 1 e `Error: <ErroIncluirExterno::…>`, o fato detectado (`LinkNaoPublicado`, `TipoNaoOferecido(ErroEscolhaExterna::…)`, `CadastroNaoConferido(FalhaCadastroExterno::…)`…); status HTTP e mensagem saneada vêm em `Transporte(Status(StatusHttpRecusado { status, mensagem_do_servidor }))`. A contagem de requisições não acompanha a falha da prévia. A inspeção local padrão conserva exatamente sua saída anterior. Ausência na tela não sai como estado: cada fato é variante tipada, como `FalhaCadastroExterno::TipoRecarregadoAusenteOuRepetido`, `FalhaCadastroExterno::ValorDoTipoRecarregadoAusente`, `FalhaCadastroExterno::LimitePdfRepetido`, `FalhaAnexo::UploadDaTelaNaoEhUnico`, `FalhaAnexo::UrlDoUploadForaDoControlador`, `ErroIncluirExterno::EnderecoDeUploadRecusado`, `ErroIncluirExterno::UploadParaOutroProcesso` e `ErroIncluirExterno::OrigemDaSessaoNaoInterpretada`.

O BDD sintético cobre abertura, GET da lista, GET do cadastro inicial e
um POST de recarga. O cenário com sinalizador `2` recusa antes do POST.
Há também BDD da alternativa SEI 5 e do tipo inicial.
