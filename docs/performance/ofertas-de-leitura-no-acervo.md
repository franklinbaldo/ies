# Ofertas de leitura que se repetem no acervo

O replay verificou os hashes dos 495 cartões de cassette das sete
instalações. A tabela cobre 14 ações de leitura. Conta respostas GET 200
cuja URL traz uma assinatura de 64 dígitos hexadecimais e uma unidade
numérica. Uma repetição significa que a mesma URL de resposta já apareceu
na mesma cassette. A última coluna conta repetições sem outro GET 200 de
`procedimento_visualizar` ou `arvore_visualizar` entre os dois acessos.

| Ação | GET 200 | Com unidade e assinatura | URL repetida | Repetida sem GET de árvore |
| --- | ---: | ---: | ---: | ---: |
| `acesso_externo_gerenciar` | 52 | 52 | 40 | 40 |
| `acompanhamento_listar` | 84 | 84 | 70 | 70 |
| `andamento_marcador_gerenciar` | 29 | 29 | 21 | 0 |
| `andamento_situacao_gerenciar` | 10 | 10 | 9 | 4 |
| `assinatura_externa_gerenciar` | 16 | 16 | 8 | 2 |
| `comentario_listar` | 40 | 40 | 24 | 8 |
| `documento_versao_listar` | 7 | 7 | 0 | 0 |
| `grupo_bloco_listar` | 84 | 84 | 70 | 70 |
| `grupo_contato_listar` | 87 | 87 | 74 | 74 |
| `grupo_email_listar` | 104 | 104 | 88 | 88 |
| `painel_controle_visualizar` | 11 | 11 | 0 | 0 |
| `procedimento_consultar_historico` | 112 | 112 | 40 | 7 |
| `protocolo_ciencia_listar` | 14 | 14 | 0 | 0 |
| `publicacao_listar` | 11 | 11 | 6 | 0 |

Para decidir se a CLI pode pular a árvore, confira na resposta do destino a
identidade do objeto e o escopo da unidade. Em publicações, as seis
repetições passaram por uma árvore entre as leituras. Em acessos externos,
foram 40 repetições diretas. Para medir a economia no IES, compare as
requisições da mesma jornada com e sem o link guardado.

[Replay das 495 cassettes](https://github.com/franklinbaldo/ies/actions/runs/48472126508) · [Código da auditoria](../../src/cassette/ofertas_acervo.rs) · [Matriz de requisições](matriz-requisicoes.md)

## Registro de andamento

Em sete instalações, os 21 GETs do formulário de andamento vieram do link
exato publicado na árvore. O formulário confirma o sistema, a unidade
numérica e o processo na ação da submissão. A sigla da unidade aparece nas
sete telas de trabalho e está ausente nos 21 históricos e nos 21 formulários.
Para reduzir a abertura com uma oferta guardada, conserve uma fonte que
confirme a sigla antes de registrar o andamento.

[Auditoria das cassettes](https://github.com/franklinbaldo/ies/actions/runs/48496293790) · [Código da auditoria](../../src/processo_andamento_registrar/acervo.rs)

## Formulário de prazo

Em oito cassettes de sete instalações, os 50 GETs que serviram formulários
válidos de definição de prazo usaram a mesma URL assinada publicada na
árvore do processo. O sistema e a unidade numérica da URL conferiram com
o Controle e com a ação do formulário em todos os casos.
[Auditoria no acervo](https://github.com/franklinbaldo/ies/actions/runs/48513347313)

Em 37 dos 50 GETs, a URL continha um identificador numérico do controle
de prazo. Nenhuma ação do formulário incluía esse identificador. Houve
nove mudanças do prazo exibido sob a mesma URL, todas com o identificador.
As gravações comprovam a atualização de um prazo existente. O código
continua abrindo a árvore para obter a oferta vigente.
[Replay da vigência da oferta](https://github.com/franklinbaldo/ies/actions/runs/48517190973)

Após excluir o prazo, o link anterior pode carregar o identificador do
controle removido. A confirmação de exclusão abre a árvore para obter
o link atualizado e relê o formulário.
[Replay da exclusão](../../src/processo_prazo_cli/acervo.rs) ·
[Releitura na CLI](../../src/processo_prazo_cli/exclusao.rs)


## Ciência em processos e documentos

As seis cassettes de ciência de Goiás, PEN3 e UnB foram verificadas com
SHA-1 do ZIP e SHA-256 da gravação. Em cada instalação, um registro de
ciência em processo e um em documento foram seguidos pela leitura da
mesma URL de árvore da abertura e pela lista de ciências. Cada cassette
também tem outro GET de ciência sem uma lista registrada na sequência.

- Goiás ([processo](../../cassettes/go/processo-ciente-go--910c91903d22.md), [documento](../../cassettes/go/documento-ciente-go--096e41dd2b77.md))
- PEN3 ([processo](../../cassettes/pen3/processo-ciente-pen3--2f9961298d69.md), [documento](../../cassettes/pen3/documento-ciente-pen3--980ed08385f0.md))
- UnB ([processo](../../cassettes/unb/processo-ciente-unb--b015a0ad02cc.md), [documento](../../cassettes/unb/documento-ciente-unb--814fd7b45517.md))


## Relacionamentos entre processos

Em duas gravações do PEN1, as sete respostas GET 200 de
`procedimento_relacionar` continham um único formulário de relacionamentos.
A ação do formulário e a URL da resposta tinham os mesmos valores
numéricos de processo, sistema e unidade. A CLI pode conferir esses três
valores na tela fresca antes de aproveitar o link guardado na prévia.

[Criação de processo relacionado](../../cassettes/pen1/processo-criar-relacionado-pen1--c8d663fd7a0c.md) ·
[Remoção de relacionamento](../../cassettes/pen1/processo-relacionar-remover-pen1--3ed1bd40300e.md)

## Autocomplete de contato e assunto

As sete cassettes `cadastro-busca` registram um POST de consulta de assunto
e dois de contato cada. A URL de cada consulta tem assinatura e o mesmo
sistema e unidade numérica do Controle. O formulário de pesquisa publica
a URL usada no POST. As duas consultas de contato usam a mesma URL em cada
cassette, inclusive quando a resposta vem vazia.

As gravações mostram um GET do formulário antes de cada consulta. Para
medir uma chamada direta, a bancada precisa reaproveitar o escopo e os
parâmetros publicados pelo formulário e comparar a resposta do POST
com a da navegação atual.

[Replay dos sete catálogos](https://github.com/franklinbaldo/ies/actions/runs/48556761691) · [Código da auditoria](../../src/pesquisa_web/selecoes/testes/catalogos.rs)

## Estatísticas da unidade

Nas cassettes originais [UnB](../../cassettes/unb/unidade-estatisticas-acervo-unb--74b641c4a8a1.md)
e [PEN1](../../cassettes/pen1/unidade-estatisticas-acervo-pen1--5c557e93a6ce.md),
a resposta ao POST traz `frmEstatisticas` com a mesma action assinada,
IDs numéricos de sistema/unidade e opções/seleção de `selOrgao` do GET
anterior. As datas da resposta diferem das do formulário inicial, e as
cassettes não registram os corpos dos POSTs para confirmar os critérios
enviados. O replay de UnB compara a consulta fria e a indexada. A leitura
fresca do formulário continua necessária para confirmar os critérios da
consulta. O replay [`replay_unidade_estatisticas_agregadas`](../../src/unidade_acervo/web/replay.rs)
não inclui PEN1.
