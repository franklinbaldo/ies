---
type: Contract
title: Exportar processo
description: Geração nativa integral ou seletiva em PDF ou ZIP
---

# Exportação integral ou seletiva (#889)

`ies processo exportar NUP --formato pdf|zip --saida ARQUIVO`

- Abre a árvore conferida e usa somente a oferta de geração publicada nela.
- GET do formulário, um POST consultivo (modo T integral ou A seletivo), GET do
  download publicado no iframe. Sem execução de JS, fallback ou retry.
- Exige mesmo processo, controlador e hash na forma observada.
- O destino local é explícito, exclusivo, com gravação privada em parcial.
  Confere HTTP 200, MIME, assinatura inicial e comprimento quando publicado;
  registra tamanho e SHA-256. Isso não equivale a validar estruturalmente
  todo PDF/ZIP nem a demonstrar completude documental.
- O recibo humano identifica formato, destino local, tamanho, SHA-256 e
  escopo solicitado (integral ou números SEI selecionados). Em ZIP seletivo,
  distingue a conferência nominal dos membros da autenticação do conteúdo;
  nos demais casos, explicita que completude e conteúdo não foram verificados.
  O JSON preserva os campos anteriores e acrescenta `escopo_solicitado`
  (`integral` ou `seletivo`), `documentos_solicitados` (lista de números SEI
  lexicais, vazia no modo integral) e `verificacao` (`transporte` ou
  `transporte_e_membros_nominais` no ZIP seletivo). Nenhum desses campos
  certifica conteúdo documental ou completude real.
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
- Perfil nominal **hipotético**: `NUMERO.ext` (anti-IES) ou
  `[ordem]-NUMERO_Tipo.ext` (exemplo do Todos), sem perder zeros. Nomes
  fora desse perfil são recusados; não é convenção universal demonstrada.
  Identidade nominal não autentica o conteúdo documental.
  O [replay seletivo da UnB](../../src/processo_exportar/selecao_zip/acervo.rs)
  cruza os dois membros do ZIP original com a árvore completa e testa a
  rejeição de uma seleção diferente. O acervo preserva a resposta do POST
  gerador e o download, e o corpo enviado não consta na gravação.
- A exportação integral permanece com as verificações anteriores. O E2E
  anti-IES testa identidade/bytes sintéticos, não o POST original nem
  paridade live. Completude da saída real permanece pendente.
