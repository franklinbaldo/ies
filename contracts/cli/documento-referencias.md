---
type: Contract
title: Inventário offline de referências documentais e processuais
description: Proposta experimental de identificação lexical de candidatos no HTML editorial local
operation: documento.referencias
---

# documento referencias (proposta R320)

`ies [--json] documento referencias --arquivo HTML [--proprio DOC] [--nup NUP]`

Lê um arquivo privado local UTF-8 e lista candidatos. `--proprio` e
`--nup` excluem as grafias informadas. O JSON publica
`escopo: texto_extraido_offline` e `candidatos`, cada um com tipo,
texto, ocorrências e estado `candidato`. Preserva zeros e agrupa por
tipo e grafia na ordem em que cada candidato aparece.

Para consultar o SEI e inserir as referências, use
[`ies documento salvar --vincular-referencias`](documento-salvar.md#vincular-referências-do-sei).

Para identificar um documento de sete dígitos, escreva o número depois de
`SEI`, como em `SEI 8447744` ou `SEI nº 8447744`.

Recorte R319/R320: dígitos ASCII; documentos de sete dígitos com rótulo SEI, oito dígitos ou dez começando por 00 e NUP no formato observado de quatro/cinco dígitos, ponto, seis dígitos, barra, quatro dígitos, hífen e dois dígitos. Letras/números Unicode, marcas combinantes e underscore adjacentes impedem extrair de um token. Contextos alheios (CPF, PJe etc.) excluídos pelo leitor. Não normaliza grafia. HTML5 do fragmento editorial, texto de nós inline e entidades; separação nos blocos e subárvores excluídas (âncoras, head/title, script/style/template, controles, noscript, atributo hidden por presença). Separadores estruturais explícitos, na entrada e na saída: `p div li td th tr table h1 h2 h3 h4 h5 h6 blockquote pre br hr section article dl dt dd address figure figcaption header footer main nav aside hgroup ul ol menu details summary`. Não interpreta CSS: não é texto renderizado. Não promete identificar todos os documentos reais ou reescrever o HTML.

Sem captura SEI aplicável à operação inteiramente offline; matriz sintética R310 e contraprovas R311/R312 e R321 preservadas. A proposta permanece DRAFT até revisão e CI.
