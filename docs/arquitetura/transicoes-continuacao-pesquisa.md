---
type: Guide
title: Transições da continuação de pesquisa
description: Opções, escopo do cursor e reaproveitamento da oferta de paginação
---

# Transições da continuação de pesquisa

[Busca de processos](../../contracts/cli/processo-buscar.md) e
[busca de documentos](../../contracts/cli/documento-buscar.md) compartilham
o mecanismo de continuação e usam escopos diferentes.

## Opções da chamada

| Entrada | Decisão | Próximo passo |
| --- | --- | --- |
| Busca sem `--continuar` | `--pagina` e os critérios informados definem uma busca nova. Sem termo, a CLI exige um critério efetivo. | A busca pelo formulário envia o POST de pesquisa e deriva a paginação da resposta. |
| `--continuar ID` sem termo nem filtros | O índice recupera termo e filtros originais. O destino é a próxima página gravada. | Tenta a oferta em cache; sem oferta elegível, refaz a pesquisa original e navega ao destino. |
| `--continuar ID --pagina N` | `N` substitui o destino salvo. A página só usa cache quando coincide com a página imediatamente seguinte da oferta guardada. | Em qualquer outro `N`, busca novamente os critérios recuperados e navega para `N`. |
| `--continuar ID` com termo explícito | Recusado pelo parser de argumentos. | Nenhuma leitura de configuração ou acesso Web. |
| `--continuar ID` com critério/filtro adicional | Recusado como uso inválido antes da configuração. | Nenhuma leitura Web. |
| `--pagina N` sem continuação, com N = 1 | A busca normal retorna a primeira página. | Não há POST extra de paginação. |

`--com-continuacao` é um argumento oculto de compatibilidade que conflita com
`--continuar`; não inicia uma retomada.

## Identidade e escopo do cursor

O ID é um token hexadecimal aleatório de 128 bits, com expiração de 24 horas.
Na leitura inicial, o índice exige simultaneamente token, escopo e prazo válido.
O escopo é um hash dos caminhos absolutos dos arquivos de origem, Controle e
cookie, e do modo `processos` ou `documentos`. Assim, IDs de tipos diferentes
ou perfis em caminhos diferentes não se resolvem entre si.

Para usar a oferta, o fluxo confere a instalação, a geração da sessão, a
unidade da URL do Controle, a sigla da unidade, a página e a coerência do
cursor. Uma unidade pedida que diverge da registrada ou uma instalação
diferente encerra a retomada com erro. Se a geração ou a oferta divergir,
a CLI refaz a pesquisa com os critérios guardados na sessão efetiva.

Quando a CLI confirma uma troca de unidade ou o efeito do POST fica
incerto, ela descarta a oferta de paginação da instalação e do cookie
usados na troca. O ID, os critérios e a página seguinte continuam
disponíveis. Uma retomada na unidade original refaz a pesquisa com os
critérios guardados. [Invalidação no índice](../../src/indice_local/links.rs)

## Reuso, fallback e atualização

Uma oferta apta contém a submissão da página seguinte derivada da resposta
anterior, além das seleções e identidades resolvidas. Se alguma conferência
da oferta falhar ou o SEI recusar o POST, a chamada refaz a pesquisa e a
paginação. A contagem de uma busca bem-sucedida inclui as requisições da
tentativa anterior.

Ao obter outra página, o ID é atualizado por comparação com o conteúdo que a
chamada leu. Se outra chamada já avançou o mesmo ID para a mesma página
seguinte, o ID original é mantido. Se o cursor vigente avançou para página
diferente, a resposta atual recebe um ID novo; o cursor concorrente permanece
intacto. Se o registro expirou ou o índice ficou indisponível durante a
publicação, a página continua válida, mas a saída não oferece ID de continuação.

## Referências de implementação

- Argumentos, critérios serializados, identidade e publicação:
  [`src/pesquisa_web/continuacao.rs`](../../src/pesquisa_web/continuacao.rs)
- Elegibilidade e fallback da oferta:
  [`src/pesquisa_web/fluxo/continuacao.rs`](../../src/pesquisa_web/fluxo/continuacao.rs)
- Leitura, expiração e avanço concorrente:
  [`src/indice_local/continuacoes.rs`](../../src/indice_local/continuacoes.rs)
- Compartilhamento entre as duas superfícies:
  [`src/processo_buscar_cli.rs`](../../src/processo_buscar_cli.rs) e
  [`src/documento_buscar_cli.rs`](../../src/documento_buscar_cli.rs)
