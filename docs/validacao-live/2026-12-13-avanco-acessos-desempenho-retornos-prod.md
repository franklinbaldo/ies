---
type: SEIObservation
title: Avanço e validação ao vivo de desempenho de processos e base de conhecimento para produção (13/12/2026)
description: Registro da implementação em IES/anti-IES e validação ao vivo em pen1..pen4, ufrj e go (unb NOT_RUN por timeout TLS de rede) das ampliações de `unidade desempenho` e `base-conhecimento buscar`
---

# Avanço de capacidades do IES — treinamento para produção (13/12/2026)

Ensaios conduzidos nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando diretórios privados temporários (`0700`/`0600`) fora do repositório, removidos ao final da validação. Nenhum cookie, senha, `infra_hash` ou URL assinada foi registrado.

## Escopo investigado e decisões empíricas

1. **`ies base-conhecimento buscar [--pagina N | --todas]` (implementado e validado)**:
   - A UFRJ publica `<div class='pesquisaBarraD'>Exibindo 1 - 10 de 15</div>` na página 1 de resultados multipágina e `15 resultados` na página 2, com links `javascript:navegar('10')` e formulário `frmPesquisaBaseConhecimento`.
   - O IES agora interpreta ambos os formatos de contador (`N resultado(s)` e `Exibindo X - Y de N`), adiciona `--pagina N` (1-based) e `--todas`, e preserva `--abrir ID` para qualquer página carregada.
2. **`ies unidade desempenho --orgao ORGAO --tipo TIPO... --detalhar [--pagina N | --todas]` (implementado e validado)**:
   - `selOrgao` aceita seleção por sigla ou valor numérico (validado na resposta pelo `<option selected>`).
   - `tipo_procedimento_auto_completar` exige codificação **UTF-8** em `palavras_pesquisa` mesmo em telas ISO-8859-1, e múltiplos tipos são enviados em `hdnTiposProcedimento` separados por `¥` (`id±descricao`).
   - Cada linha do quadro publica `abrirDetalhe('controlador.php?acao=estatisticas_detalhar_desempenho&...')` com tabela `frmEstatisticasDesempenhoDetalhe` paginada via Infra (50 registros por página), agora exposta em `--detalhar` com `--pagina N` e `--todas`.
3. **`ies usuario listar-acessos` e `ies unidade retornos` (avaliados ao vivo, sem alteração)**:
   - Em todas as 6 instalações alcançáveis (`pen1..pen4`, `ufrj`, `go`), `infra_acesso_usuario_listar` exibe sempre no máximo 10 acessos sem paginação.
   - `retorno_programado_listar` teve 0–4 registros no período (`2026-11` e `2026-12`), sem exemplo multipágina observável para validação.
4. **Liberação para produção**:
   - Ambos os comandos ampliados são leituras Web sem trava de treinamento e operam diretamente em produção com a sessão autenticada.

## Resumo da validação ao vivo (13/12/2026)

| Instalação | `base-conhecimento buscar` | `unidade desempenho` (`--orgao`, `--tipo`, `--detalhar`) |
| --- | --- | --- |
| `pen1` (`TESTE`) | `0` resultados em consulta vazia e `--todas` | `69` tipos base; `--orgao ORGAO1 --tipo "Demanda do e-SIC" --detalhar` -> `50` de `344` na pág. 1 (`1 a 50`) e `50` na pág. 2 (`51 a 100`); `--tipo "Câmara dos Deputados" --detalhar --todas` -> `11` processos; `--pagina 99` recusada |
| `pen2` (`TESTE`) | Sessão ativa e HTML compatível | `--orgao ORGAO2` -> `31` tipos; `--tipo "Arrecadação: Cobrança" --detalhar --todas` -> `82` de `82` processos (`1 a 82`) |
| `pen3` (`TESTE`) | Sessão ativa e HTML compatível | `--orgao ORGAO` -> `18` tipos retornados |
| `pen4` (`TESTE`) | Sessão ativa e HTML compatível | `--orgao ORGAO4` -> `20` tipos retornados |
| `ufrj` (`PR-P`) | Termo `de`: `--pagina 1` (`10` de `15`), `--pagina 2` (`5` de `15`), `--todas` (`15` de `15` em `2` páginas), `--pagina 2 --abrir 12` (`507` chars), `--pagina 3` recusada | `--orgao UFRJ` -> `54` tipos; `--tipo "Administração dos Campi: Gestão de Projetos Urbanos" --detalhar --todas` -> `85` de `85` processos (`1 a 85`) |
| `go` (`CGE/GETEC-18153`) | Sessão ativa | Menu `gerar_estatisticas_desempenho_processos` ausente na unidade; recusa controlada (`Menu de desempenho indisponível na unidade ativa`) |
| `unb` | `NOT_RUN` (timeout de conexão HTTPS nesta rede) | `NOT_RUN` (timeout de conexão HTTPS nesta rede) |
