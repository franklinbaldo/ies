---
type: Contract
title: Exportar processo
description: Geração nativa integral ou seletiva em PDF ou ZIP
---

# Exportação integral ou seletiva (#889)

`ies processo exportar NUP --formato pdf|zip --saida ARQUIVO`

- Para exportação integral, pode reusar a oferta que uma árvore conferida
  publicou na mesma instalação, sessão e unidade. Confere processo e escopo
  numérico no formulário fresco. Se a oferta devolver 404 ou 410, ou se o
  formulário divergir, a CLI abre a árvore antes do POST.
- Para seleção por número de documento, abre a árvore fresca e usa a oferta
  que ela publica.
- Envia um GET do formulário, um POST consultivo (T integral ou A seletivo) e
  um GET do arquivo oferecido no iframe. Usa o controlador e a assinatura
  observados e faz uma única tentativa de geração.
- O destino local é explícito, exclusivo, com gravação privada em parcial.
  Confere HTTP 200, MIME, assinatura inicial e comprimento quando publicado;
  registra tamanho e SHA-256. Para ZIP integral, também confere o diretório
  central e os cabeçalhos locais, sem descompactar os membros. Para PDF,
  a conferência se limita ao transporte e à assinatura inicial.
- O recibo humano identifica formato, destino local, tamanho, SHA-256 e
  escopo solicitado (integral ou números SEI selecionados). Em ZIP seletivo,
  distingue a conferência nominal dos membros da autenticação do conteúdo;
  nos demais casos, explicita que completude e conteúdo não foram verificados.
  O JSON permanece inalterado.
- Ausência de oferta, sessão, formato, resposta ou arquivo válido é falha.
- Limite de bytes reutiliza IES_LIMITE_ANEXO_BYTES. Somente o POST gerador
  e o GET do arquivo gerado usam espera de 300 s por leitura de transporte,
  conforme o oráculo Todos; não é prazo total. Conexão, escrita e demais
  pedidos (inclusive GET do formulário) mantêm a política padrão de 30 s.
- PDF ou ZIP seletivo: `--documentos DOCUMENTO` repetível, Nº SEI
  exato (zeros preservados); o ID interno é resolvido univocamente na árvore
  e não pode repetir.
  Seleção desconhecida falha antes do POST gerador. A modalidade A e o
  oculto hdnDocumentosApenas estão presentes no HTML original. A composição
  id±título com ¥ usa o primitivo de lupa e é hipótese baseada no Todos.
- PDF seletivo: comprova a seleção solicitada no formulário e verifica a
  resposta com as mesmas regras de transporte do PDF integral; não comprova
  identidade, quantidade de páginas ou completude do conteúdo recebido.
- Antes de publicar ZIP seletivo, verifica o contêiner pelo descritor
  original, sem extrair arquivos: um membro regular por Nº SEI solicitado,
  sem duplicatas, faltantes ou alheios, com leitura até EOF (CRC) e limite
  agregado de bytes expandidos igual ao limite de download.
- Perfil nominal observado em produção e treinamento: `NUMERO.ext` (anti-IES) ou
  `[ordem]-NUMERO_Tipo.ext` (SEI 4.x/5.x), sem perder zeros. Nomes
  fora desse perfil são recusados. Identidade nominal não autentica o conteúdo documental.
  O [replay seletivo da UnB](../../src/processo_exportar/selecao_zip/acervo.rs)
  cruza os dois membros do ZIP original com a árvore completa e testa a
  rejeição de uma seleção diferente. O acervo preserva a resposta do POST
  gerador e o download, e o corpo enviado não consta na gravação.
- O [replay do ZIP da UnB](../../src/processo_exportar/acervo.rs) aplica a
  conferência estrutural ao download gravado. A completude documental da
  exportação integral permanece sem prova.
- Validado ao vivo (integral e `--documentos`, PDF e ZIP, inclusive anexos e
  tipos com acentuação/espaços) em `pen1`..`pen4`, `ufrj` e `go` em 13/12/2026
  (`unb` inacessível `NOT_RUN`), conforme [relatório live](../../docs/validacao-live/2026-12-13-avanco-comentarios-exportar-estatisticas-prod.md).
