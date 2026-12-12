---
type: SEIObservation
title: Avanço e validação ao vivo de capacidades do IES em treinamento (12/12/2026)
description: Registro vivo dos ensaios nas instalações públicas de treinamento (pen1..pen4, ufrj, go; unb NOT_RUN por timeout externo) para validar capacidades pendentes e liberar uso em produção
---

# Avanço de capacidades do IES — treinamento para produção (12/12/2026)

Ensaios conduzidos com o binário `ies` compilado nesta branch contra as instalações públicas de treinamento ([credenciais públicas](../interfaces/credenciais-de-treinamento.md)), usando sessões descartáveis `0700`/`0600` fora do repositório, prévia explícita antes de cada escrita, confirmação única (`--confirmar`) sem retry automático e releitura independente do efeito.

## Conectividade inicial

- `pen1`, `pen2`, `pen3`, `pen4`, `ufrj`, `go`: acessíveis (`HTTP 301` na raiz `/sei`).
- `unb` (`https://sei.treinamento.unb.br/sei`): `NOT_RUN` por timeout de conexão HTTPS externo.

## Escopo de investigação e validação

1. **`ies documento criar-relacionada`** (`Escrita::DocumentoCriarRelacionada` em [src/origem_de_treinamento.rs](../../src/origem_de_treinamento.rs)): verificar se alguma das instalações de treinamento possui documento publicado efetivo oferecendo `publicacao_gerar_relacionada` para validar prévia, `--confirmar`, releitura e promover para produção.
2. **`ies documento cancelar`** ([contracts/cli/documento-cancelar.md](../../contracts/cli/documento-cancelar.md)): verificar quando o SEI real oferece `documento_cancelar`, executar prévia, confirmação única e releitura nas instalações de treinamento e promover/documentar conforme evidência.
3. **`ies documento criar --nivel restrito`** e **`ies processo juntar --acesso restrito`**: investigar suporte a `--hipotese-legal` e seleção de nível restrito nas instalações de treinamento.
4. **`ies documento salvar --confirmar`** e **`--vincular-referencias`**, **`ies processo exportar`** (PDF/ZIP integral e seletivo), **`ies bloco listar --pagina`**, **`ies unidade listar-lixeira`**, **`ies unidade sobrestados`** e demais comandos com validação pendente: testar ao vivo nas 6 instalações acessíveis para detectar falhas reais e corrigi-las.
