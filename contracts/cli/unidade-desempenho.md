---
type: CommandContract
title: Consultar o desempenho dos processos da unidade
operation: unidade.desempenho
command: ies unidade desempenho --de DATA --ate DATA [--concluidos] [--orgao ORGAO] [--tipo TIPO...] [--detalhar [--pagina N|--todas]]
effect: read
implementation: complete
---

# Consultar o desempenho dos processos da unidade

```sh
ies --json unidade desempenho --de 2026-01-01 --ate 2026-12-31
ies --unidade SIGLA unidade desempenho --de 01/11/2026 --ate 30/11/2026 --concluidos
ies --json unidade desempenho --de 2026-01-01 --ate 2026-12-31 --orgao ORGAO1 --tipo "Demanda do e-SIC" --detalhar --todas
```

A consulta usa a unidade ativa. As datas aceitam `AAAA-MM-DD` ou
`DD/MM/AAAA`. A opção `--concluidos` restringe aos processos concluídos.
`--orgao` seleciona o órgão oferecido em `selOrgao` (sigla ou valor).
`--tipo` (repetível) resolve cada tipo via autocompletar
(`tipo_procedimento_auto_completar`, em UTF-8) e preenche
`hdnTiposProcedimento`. `--detalhar` abre `estatisticas_detalhar_desempenho`
para cada tipo retornado, com paginação Infra opcional via `--pagina N`
ou `--todas`.

Sem filtros, a consulta usa três requisições (ou duas com o menu no
índice). Cada `--tipo` soma um POST AJAX; `--detalhar` soma um GET por
item e os POSTs das páginas pedidas em `frmEstatisticasDesempenhoDetalhe`.
A CLI confere período, modo, órgão, tipos e páginas antes de publicar.

O JSON inclui `unidade`, `de`, `ate`, `concluidos`, `total` e `itens`
(`orgao` e `tipos` quando filtrados). Cada item contém `tipo`, `quantidade`
e `tempo_medio`, além de `detalhes` (`total_declarado`, `faixa_observada`,
`pagina_atual` e `processos`) quando `--detalhar` é usado.

Ensaio ao vivo em PEN1..PEN4, UFRJ e recusa em Goiás (13/12/2026), além de
[replay](https://github.com/franklinbaldo/ies/actions/runs/47887045855)
em Goiás, UnB e PEN1.
