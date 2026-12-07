---
type: SEIObservation
title: Controles da pesquisa avançada do SEI e ensaios da CLI
description: Inventário dos formulários gravados e validação em Goiás e no PEN3
---

# Pesquisa avançada do SEI

As sete cassettes `pesquisa-paginas-*` registram o formulário
`frmPesquisaProtocolo`. Goiás, PEN2, PEN3, PEN4 e UFRJ publicam os mesmos
30 nomes de controles de entrada. PEN1 e UnB publicam 28. Os dois campos
ausentes são os limites da faixa de valor.

| Grupo | Controles da Web |
| --- | --- |
| Escopo | Processos ou documentos, considerar documentos ao buscar processos, documentos gerados ou externos e pesquisa em tramitações |
| Origem e pessoas | Órgãos geradores, restrição por órgão, unidade geradora, assinante, contato, papéis de interessado, remetente e destinatário e três usuários geradores |
| Identidade e conteúdo | Protocolo, pesquisa livre, assunto, descrição, observação, tipo de processo, série documental, número próprio e nome na árvore |
| Faixas | Datas inicial e final, tipo de data e valores mínimo e máximo |

Cada opção de autocomplete usa a consulta declarada no formulário.
O de unidade recebe os órgãos selecionados. O de assinante solicita
usuários internos e externos. A UnB omite o parâmetro de retorno
múltiplo dos autocompletes de contato e assinante. O de usuário gerador
inclui inativos e preenche a sigla publicada.

Os replays conferem a derivação sobre o formulário de Goiás e as
identidades devolvidas na UnB e no PEN3. As cassettes preservam as
telas e respostas usadas como oráculo. A coorte do anti-IES permanece
restrita aos critérios que ela registra.
[Pesquisa de processos](../../contracts/cli/processo-buscar.md) ·
[Pesquisa de documentos](../../contracts/cli/documento-buscar.md) ·
[Replay focal](https://github.com/franklinbaldo/ies/actions/runs/47719185399)

## Ensaios da CLI

O binário Windows de `0a63ca5e` consultou as instalações de treinamento
de Goiás e do PEN3. O código da CLI permaneceu igual na revisão de
integração `aff7b84c`.

| Instalação | Pesquisa | Resultado | Requisições |
| --- | --- | --- | --- |
| Goiás | Assunto `03.07.01.03` e data de inclusão | Seis processos | 4 |
| Goiás | Unidade geradora | Onze processos | 4 |
| Goiás | Unidade geradora, página 2 | Segunda página com o mesmo total | 5 |
| Goiás | Texto em documentos gerados, órgão gerador, restrição e data de geração | Sem resultado | 3 |
| Goiás | Considerar documentos, texto, tramitações e faixa de valor | Sem resultado | 3 |
| Goiás | Considerar documentos, série, número próprio, nome na árvore, descrição e observação | Sem resultado | 3 |
| Goiás | Documentos externos por descrição e observação | Sem resultado | 3 |
| PEN3 | Assunto `930.a` | Sem resultado | 4 |
| PEN3 | Contato como remetente ou destinatário | Sem resultado | 4 |
| PEN3 | Usuário gerador por sigla | Sem resultado | 4 |
| PEN3 | Assinante por sigla | Sem resultado | 4 |

Em Goiás, a série `Oficio` passou. `Ofício` recebeu uma recusa antes do
POST da pesquisa porque o formulário publica o rótulo sem acento.
[Build Windows](https://github.com/franklinbaldo/ies/actions/runs/47718775052) ·
[PR #1018](https://github.com/franklinbaldo/ies/pull/1018)
