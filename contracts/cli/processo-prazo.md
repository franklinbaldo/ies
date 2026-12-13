---
type: CommandContract
title: Controle de prazo do processo
operation: processo.prazo
command: ies processo prazo NUP [--ate DD/MM/AAAA | --dias N [--dias-uteis] | --excluir] [--confirmar]
effect: read-and-preview-write-process-state
implementation: implemented
---

# `ies processo prazo NUP` (Refs #272)

Lê, prevê e confirma o controle de prazo pela tela Web oferecida na barra
do processo (`--ate`, `--dias [--dias-uteis]`) ou pela lista de prazos da
unidade (`--excluir`). Em todas as origens autorizadas (treinamento e
produção via [`Escrita::ProcessoPrazo`](../../src/origem_de_treinamento.rs)),
`--confirmar` envia uma única requisição POST e confere o efeito por
releitura independente.

## Entrada e saída

- `NUP`: validado antes dos arquivos; uso inválido é saída 2.
- `--ate DD/MM/AAAA`: data certa, calendário gregoriano e ano positivo.
- `--dias N`: 1 a 999 dias positivos; a contagem exata é do SEI.
- `--dias-uteis`: conta `--dias` em dias úteis (`chkSinDiasUteis`), exige
  `--dias` e conflita com `--ate` e `--excluir`.
- `--excluir`: exclusivo com `--ate`, `--dias` e `--dias-uteis`. Se a
  lista de prazos da unidade for paginada, percorre as páginas seguintes
  pelo paginador Infra até localizar o NUP.
- `--confirmar`: exige `--ate`, `--dias` ou `--excluir`; envia um único POST
  e executa releitura independente antes de declarar sucesso.
- `--unidade`: conferida na abertura pela tela do processo.
- Saída JSON: `nup`, `id_procedimento`, `unidade`, `origem=web`,
  `atual` (`sem_prazo`, `data`, `dias` ou `concluido`), `solicitado`
  (`ate`, `dias` com `dias_uteis: true` opcional, ou `excluir`),
  `campos_da_previa`, `confirmado` e `requisicoes`. Para `--dias --dias-uteis`,
  a confirmação exige que a data relida avance de forma compatível com os
  dias úteis e que `chkSinDiasUteis` exista na tela antes do POST.

## Caminho e orçamento

1. Abrir o processo por `ies processo NUP`, com unidade exigida e
   sem andamentos/propriedades/marcadores. O número de GETs varia
   conforme o índice, como no contrato de abertura.
2. A barra do nó `PROCESSO` precisa publicar um único link assinado
   `controle_prazo_definir`, com `id_procedimento` igual ao aberto.
3. Mais **um GET** da tela assinada; nenhum POST em leitura ou prévia.
4. Ler exclusivamente o formulário `frmControlePrazoCadastro`, método
   POST, ação e id do processo conferidos, ocultos de identidade,
   `sbmDefinirControlePrazo`, `rdoPrazo` (data 1, dias 2,
   opcionalmente concluir 3), `txtPrazo`, `txtDias`,
   `chkSinDiasUteis`. Controle duplicado, desabilitado, alterado
   ou de outro processo: falha fechada. Atributos via
   `html_atributos`, nunca executar JavaScript.
5. A prévia para dias limpa `txtPrazo`, e a prévia por data limpa
   `txtDias`; só inclui `chkSinDiasUteis` quando `--dias-uteis` é pedido.

Orçamento esperado: **abertura + 1 GET** para leitura e prévia;
na confirmação, **abertura + GET do formulário + 1 POST
+ 1 GET de verificação** (4 + 6 sem índice e 4 + 5 com índice frio na
jornada prévia + confirmação). Uso inválido resulta em **zero requisições**.
Uma resposta inconclusiva após o POST retorna código 1 sem retry,
redirecionamento seguido ou restauração de tela.

## Falhas e subcódigos

| Erro (stderr) | Condição |
| --- | --- |
| `ErroPrazo::OpcoesIncompativeis` | Combinação de opções mutuamente exclusivas |
| `ErroPrazo::DataInvalida` | Data não existe |
| `ErroPrazo::DiasInvalidos` | Contagem fora da faixa |
| `ErroPrazo::FormularioDeOutroDestino` | O `action` do formulário não é `controle_prazo_definir` em `controlador.php` |
| `ErroPrazo::IdDoProcessoAusenteNoFormulario` | O formulário não traz `hdnIdProcedimentos` |
| `ErroPrazo::OpcoesDoPrazoAusentes` | O formulário não publica as opções `rdoPrazo` |
| `ErroPrazo::PrazoAtualIlegivel` | A opção marcada ou os dias não formam um prazo |
| `ErroPrazo::OutroProcesso` | Identidade distinta |
| `ErroLinkPrazo::BarraNaoInterpretada` | Barra sem leitura segura |
| `ErroLinkPrazo::LinksRepetidos` | Múltiplas ações de prazo |
| `ErroLinkPrazo::EnderecoNaoReconhecido` | URL fora da forma segura |
| `ErroLinkPrazo::EnderecoDeOutroProcesso` | URL de outro processo |
| `FalhaDoPrazo::ControleNaoOferecidoNaBarra` | Ação ausente |
| erro do clap (saída 2) | `--confirmar` sem `--ate`, `--dias` ou `--excluir`, ou `--dias-uteis` sem `--dias` (saída 2) |

Falhas do transporte e da abertura preservam os subcódigos específicos das
respectivas peças; não se publicam cookies nem URLs assinadas.

## Evidências

- **Replay do acervo e bancada E2E (`anti-ies` + SQLite):**
  [`aies_prazo_cli.rs`](../../tests/aies_prazo_cli.rs) e
  [`processo_prazo_cli/acervo.rs`](../../src/processo_prazo_cli/acervo.rs),
  cobrindo `--ate`, `--dias`, `--dias --dias-uteis` e `--excluir`, incluindo
  falha sem retry após resposta HTTP 403 pós-escrita.
- **Validação ao vivo (13/12/2026):** ciclo completo (`--ate`, `--dias`,
  `--dias 7 --dias-uteis`, lista em `unidade listar-prazos` e `--excluir`
  com releitura `sem_prazo`) validado nas 6 instalações públicas alcançáveis
  (`pen1..pen4`, `ufrj`, e `go` onde `--ate`, `--dias 5` e `--excluir`
  confirmaram e `--dias 7 --dias-uteis --confirmar` encontrou HTTP 500
  externo do ambiente de treinamento `Veículo de Publicação`, falhando
  fechado sem retry; `unb` `NOT_RUN` por timeout externo).
  [Relatório ao vivo](../../docs/validacao-live/2026-12-13-avanco-prazos-lixeira-e-capacidades-prod.md)
