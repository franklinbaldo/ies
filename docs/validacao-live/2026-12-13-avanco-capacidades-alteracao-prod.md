---
type: SEIObservation
title: Avanço de capacidades do IES — alteração composta e gestão de grupos em treinamento para produção (13/12/2026)
description: Registro vivo da ampliação de ies processo alterar (múltiplos assuntos/interessados e combinação livre de campos) e ies grupo-envio alterar (--membro), com testes E2E no anti-IES e validação nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb NOT_RUN por DNS externo)
---

# Avanço de capacidades do IES — 13/12/2026

Ensaios executados com o binário `ies` compilado nesta branch contra as instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando diretórios privados temporários `0700` e arquivos `0600` em `/tmp` (removidos ao final), prévia explícita antes de cada escrita, confirmação única (`--confirmar`, sem retry automático) e releitura independente do efeito. Nenhum cookie, senha, `infra_hash` ou URL assinada foi gravado no repositório.

## Frentes entregues e liberadas para produção

1. **`ies processo alterar` com edição cadastral composta e associações múltiplas**:
   - Repetição de `--incluir-assunto`, `--retirar-assunto`, `--incluir-interessado` e `--retirar-interessado`.
   - Combinação livre de `--tipo`, `--especificacao`, `--observacao`, inclusão/retirada de assuntos, inclusão/retirada de interessados e `--nivel` (`--hipotese-legal`) em uma única prévia e uma única gravação (`hdnFlagProcedimentoCadastro=2`, precedida apenas pela recarga de tipo `hdnFlagProcedimentoCadastro=1` quando `--tipo` muda), preservando compatibilidade integral com as saídas JSON e textuais dos dez formatos legados.
   - Contrato atualizado em [processo-alterar.md](../../contracts/cli/processo-alterar.md); liberação em produção mantida para `Escrita::ProcessoAlterar` em [`src/origem_de_treinamento.rs`](../../src/origem_de_treinamento.rs).
2. **`ies grupo-envio alterar --membro`**:
   - Substituição completa da lista de membros via `--membro` repetível (conflitando com `--adicionar` e `--remover`), com paridade com `ies grupo-envio criar` e `ies grupo-contato alterar`, mantendo `Escrita::GrupoEnvioAlterar` liberada para produção em [`src/origem_de_treinamento.rs`](../../src/origem_de_treinamento.rs).

## Conectividade inicial

- `pen1`, `pen2`, `pen3`, `pen4`, `ufrj`, `go`: acessíveis (`HTTP 301` na raiz `/sei`).
- `unb` (`https://treinamento.sei.unb.br/sei/`): `NOT_RUN` (`curl: (6) Could not resolve host: treinamento.sei.unb.br`).

## Matriz de validação ao vivo (13/12/2026)

| Instalação (Unidade) | `ies processo alterar` composto (`--tipo` + textos + múltiplos assuntos/interessados + releitura) | `ies grupo-envio alterar --membro` (prévia + confirmação única + no-op + `obter` + `excluir`) | Limpeza |
| --- | --- | --- | --- |
| `pen1` (`TESTE`) | **PASS** — `043695/2026-61` (etapa 1: 7 reqs prévia / 12 reqs conf. com recarga de tipo e 2 assuntos + 2 interessados; etapa 2: 3 reqs prévia / 7 reqs conf. retirando assunto/interessado e limpando observação); `043699/2026-40` (composto `--nivel restrito --hipotese-legal` + `--especificacao` + `--incluir-assunto` em 9 reqs, retorno `--nivel publico` + `--especificacao` em 7 reqs) | **PASS** — `id=10` (`COMPRAS`, `TESTE_1_1` → `TESTE_1_1`, no-op `nada_a_fazer`, `obter` conferido) | Concluídos (`043695/2026-61`, `043699/2026-40`) e `grupo-envio` `10` excluído |
| `pen2` (`TESTE`) | **PASS** — `98290.000208/2026-52` (`req1=12`, `req2=7`, assuntos finais `['001', '002.01']`, interessado `['ciclano da silva']`) | **PASS** — `id=8` (`TESTE_1_2`, `obter` conferido) | Processo concluído e `grupo-envio` `8` excluído |
| `pen3` (`TESTE`) | **PASS** — `98390.000158/2026-85` (`req1=12`, `req2=7`, assuntos finais `['001', '002']`, interessado `['Fulano da Silva']`) | **PASS** — `id=7` (`TESTE_1_2`, `obter` conferido) | Processo concluído e `grupo-envio` `7` excluído |
| `pen4` (`TESTE`) | **PASS** — `98490.000177/2026-83` (`req1=12`, `req2=7`, assuntos finais `['001', '002']`, interessado `['felipe lopes da silva']`) | **PASS** — `id=5` (`TESTE_1_2`, `obter` conferido) | Processo concluído e `grupo-envio` `5` excluído |
| `ufrj` (`PR-P`, SEI 4.1.5) | **PASS** — `99079.901895/2026-01` (`req1=12`, `req2=7`, assunto final `['00.01.06']`, interessado `['ANDERSON SANTOS DA SILVA']`) | **PASS** — `id=32` (`ADCENTRAL/SUPERTIC`, `obter` conferido) | Processo concluído e `grupo-envio` `32` excluído |
| `go` (`CGE/GETEC-18153`, SEI 5.0.3) | **PASS** — `202611867000243` (`req1=12`, `req2=7`, assuntos finais `['00.04.02.05', '00.04.03.01']`, interessado `['1 SGT 33.999 CESAR APARECIDO DA SILVA/ B1 CAS 4 TURMA.']`) | **PASS** — `id=1201` (`ABC/ADG-05937`, `obter` conferido) | Processo concluído e `grupo-envio` `1201` excluído |
| `unb` | `NOT_RUN` (DNS externo `treinamento.sei.unb.br` sem resolução) | `NOT_RUN` (DNS externo) | — |

## Achados observados nos ensaios reais

- **Recarga de tipo em edição composta**: quando `--tipo` muda na mesma chamada em que `--incluir-assunto`/`--retirar-assunto` são usados, o SEI real acrescenta o assunto sugerido do novo tipo durante a recarga (`hdnFlagProcedimentoCadastro=1`). O fluxo composto do IES reaplica as inclusões/retiradas sobre a tela recarregada, preserva essa sugestão do novo tipo e conclui em um único POST salvador (`hdnFlagProcedimentoCadastro=2`), batendo integralmente com a releitura independente (`--ids-propriedades`) nas seis instalações.
- **Descoberta de membros para `--membro`**: `ies unidade listar-destinos` retorna `sigla` e `descricao`; na lupa de unidades do grupo de envio, o argumento `--membro` deve informar a `sigla` unívoca (sem sufixo `- descrição`).
