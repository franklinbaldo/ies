---
type: SEIObservation
title: Avanço e validação ao vivo de capacidades do IES — bloco alterar múltiplo, documento comentarios paginado, processo enviar multi-grupo e documento criar --copia-editavel (13/12/2026)
description: Registro vivo de validação nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb NOT_RUN por timeout de rede) habilitando o uso completo em produção
---

# Avanço de capacidades do IES — 13/12/2026

Ensaios executados nas instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões efêmeras `0700` e arquivos `0600` fora do repositório, com prévia explícita antes de cada escrita, confirmação única (`--confirmar`, sem retry automático), releitura independente do efeito e limpeza completa dos artefatos descartáveis antes da integração. Nenhuma credencial, cookie, `infra_hash` ou URL assinada foi registrada.

## Frentes entregues e liberadas em produção

1. **`ies bloco alterar` com múltiplos destinos (`--para` e `--retirar-para` repetíveis)**:
   - Acrescenta e/ou retira múltiplas unidades de destino em uma única prévia e único `POST` em `frmBlocoCadastro` (`selUnidades`), preservando compatibilidade JSON nos casos singulares (`destino`/`retirar`) e publicando `destinos`/`retirar_destinos` nos casos múltiplos.
2. **`ies documento comentarios NUMERO [--pagina N | --todas]`**:
   - Paginação Infra (`--pagina N` e `--todas`, via `paginacao_infra::coletar_alcance`) em `frmComentarioLista` para comentários documentais, com atualização correspondente no simulador `anti-ies` e suporte à releitura paginada em `ies documento comentar`.
3. **`ies processo enviar` com múltiplos grupos (`--grupo` repetível, opcionalmente com `--para`)**:
   - Aceita múltiplos `--grupo ID` na mesma tramitação, unindo e deduplicando as unidades destinatárias por ID antes de um único `POST` de envio.
4. **`ies documento criar --copia-editavel <PASTA>`**:
   - Permite escolher o diretório de gravação da cópia editável HTML (`.v1.html` / `.v2.html`) após `--confirmar` (em paridade com `ies documento criar-relacionada`), validando a pasta antes de abrir sessão/rede.

### Liberação para produção

Todas as variantes de `Escrita` envolvidas (`BlocoAlterarDestino`, `ProcessoEnviarGrupo`, `DocumentoComentar`, `DocumentoCriar`, `DocumentoCriarTextoPadrao`, `DocumentoCriarModelo`, além de criação/exclusão de blocos e grupos de envio) já possuem `aprovada_em_treinamento() == true` em [`origem_de_treinamento.rs`](../../src/origem_de_treinamento.rs), ficando plenamente disponíveis em produção após a validação ao vivo.

## Resultados ao vivo nas instalações de treinamento (13/12/2026)

| Instalação | Unidade / Órgão | `bloco alterar` (`--para` x2 e `--retirar-para` x2) | `documento comentarios` (`--pagina 1`, `--todas`, `--pagina 99`) | `processo enviar` (`--grupo` x2 deduplicado) | `documento criar --copia-editavel <PASTA>` | Limpeza |
| --- | --- | --- | --- | --- | --- | --- |
| `pen1` | `TESTE` (`ORGAO1`) | **PASS** (bloco `135`: `+COMPRAS,+TESTE_1_1` → 2 atuais → retirar → 0 atuais) | **PASS** (doc `0012803`: `0` → `comentar` → `p1=1`, `--todas=1`, `p99` recusada) | **PASS** (`043748/2026-44`, grupos `17,18` → `['COMPRAS','TESTE','TESTE_1_1']`) | **PASS** (doc `0012803`, `0012803.v2.html` na pasta escolhida, CWD limpo) | `bloco excluir`, `grupo-envio excluir`, `processo concluir`: `rc=0` |
| `pen2` | `TESTE` (`ORGAO2`) | **PASS** (bloco `38`: `+TESTE_1_1,+TESTE_1_2` → 2 atuais → retirar → 0 atuais) | **PASS** (doc `0002253`: `0` → `comentar` → `p1=1`, `--todas=1`, `p99` recusada) | **PASS** (`98290.000218/2026-98`, grupos `13,14` → `['TESTE','TESTE_1_1','TESTE_1_2']`) | **PASS** (doc `0002253`, `0002253.v2.html` na pasta escolhida, CWD limpo) | `bloco excluir`, `grupo-envio excluir`, `processo concluir`: `rc=0` |
| `pen3` | `TESTE` (`ORGAO`) | **PASS** (bloco `49`: `+TESTE_1_1,+TESTE_1_2` → 2 atuais → retirar → 0 atuais) | **PASS** (doc `0001147`: `0` → `comentar` → `p1=1`, `--todas=1`, `p99` recusada) | **PASS** (`98390.000171/2026-34`, grupos `12,13` → `['TESTE','TESTE_1_1','TESTE_1_2']`) | **PASS** (doc `0001147`, `0001147.v2.html` na pasta escolhida, CWD limpo) | `bloco excluir`, `grupo-envio excluir`, `processo concluir`: `rc=0` |
| `pen4` | `TESTE` (`ORGAO4`) | **PASS** (bloco `40`: `+TESTE_1_1,+TESTE_1_2` → 2 atuais → retirar → 0 atuais) | **PASS** (doc `0001005`: `0` → `comentar` → `p1=1`, `--todas=1`, `p99` recusada) | **PASS** (`98490.000188/2026-63`, grupos `10,11` → `['TESTE','TESTE_1_1','TESTE_1_2']`) | **PASS** (doc `0001005`, `0001005.v2.html` na pasta escolhida, CWD limpo) | `bloco excluir`, `grupo-envio excluir`, `processo concluir`: `rc=0` |
| `ufrj` | `PR-P` (`UFRJ`) | **PASS** (bloco `539`: `+ADCENTRAL,+ADCENTRAL/GR` → 2 atuais → retirar → 0 atuais) | **PASS** (doc `0003298`: `0` → `comentar` → `p1=1`, `--todas=1`, `p99` recusada) | **PASS** (`99079.901917/2026-24`, grupos `40,41` → `['ADCENTRAL','ADCENTRAL/GR','PR-P']`, após falha transitória `Rede` em processo anterior concluído) | **PASS** (doc `0003298`, `0003298.v2.html` na pasta escolhida, CWD limpo) | `bloco excluir`, `grupo-envio excluir`, `processo concluir`: `rc=0` |
| `go` | `CGE/GETEC-18153` (`SEAD`) | **PASS** (bloco `275444`: `+SEAD/-18214,+SEAD/-21257` → 2 atuais → retirar → 0 atuais) | **PASS** (doc `8449084`: `0` → `comentar` → `p1=1`, `--todas=1`, `p99` recusada) | **PASS** (`202611867000256`, grupos `1207,1208` → `['CGE/GETEC-18153','SEAD/-18214','SEAD/-21257']`) | **PASS** (doc `8449084`, `8449084.v2.html` na pasta escolhida, CWD limpo) | `bloco excluir`, `grupo-envio excluir`, `processo concluir`: `rc=0` |
| `unb` | `UnB` | `NOT_RUN` | `NOT_RUN` | `NOT_RUN` | `NOT_RUN` | Timeout de conexão externa (`curl exit 28` em 10s) |
