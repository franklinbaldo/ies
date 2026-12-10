# Auditoria da jornada do bloco de assinatura

Esta auditoria compara a jornada completa com o índice desligado, inicialmente
vazio e previamente aquecido por uma lista de blocos de assinatura no mesmo
SQLite, sessão e unidade `TESTE`. A oferta anterior é validada pelo escopo da
unidade; a bancada guarda sua trilha separada da jornada.

## Ofertas da lista e da criação

A lista inicial faz 2 GETs: Controle e lista de assinatura. Com a oferta
guardada, a criação confirmada faz 4 requisições: GET da lista oferecida, GET
do cadastro, POST único de criação e GET independente da lista para comprovar
novidade. Sem aquecimento, a criação faz 5: adiciona o GET do Controle.
Portanto, aquecer previamente economiza um GET dentro da criação, mas seu custo
é 2: `2 + 4 = 6`, contra 5 na criação fria.

O GET do cadastro não pode ser removido: o botão `btnNovo` da lista publica o
link assinado, e o formulário publica campos, grupo padrão e botão de submissão.
O GET da lista após o POST também fica: a criação exige comparação da lista
antes e depois para aceitar o identificador, descrição e estado novos. Reusar a
lista anterior como confirmação do efeito não provaria a novidade.

## Jornada completa

| Etapa | Sem índice | Índice vazio | Lista aquecida |
| --- | ---: | ---: | ---: |
| Aquecimento da lista | — | — | 2 |
| Criar bloco | 5 | 5 | 4 |
| Acrescentar destino oferecido | 10 | 8 | 8 |
| Incluir documento | 11 | 9 | 9 |
| Listar | 2 | 1 | 1 |
| Prévia de disponibilização | 5 | 4 | 4 |
| Confirmar disponibilização | 10 | 8 | 8 |
| **Total, incluindo aquecimento** | **43** | **35** | **36** |

A bancada anti-IES executa as três variantes na mesma unidade sintética. A
variante aquecida inicia uma chamada `bloco listar --tipo assinatura` com o
índice ativo; suas duas requisições são registradas à parte. As seis etapas
mantêm uma trilha própria. A fixture oferece a unidade receptora pelo catálogo
sintético e a CLI a acrescenta com `bloco alterar --para`.

Cada variante compara recibos após retirar apenas a contagem de requisições,
confirma os POSTs mutadores esperados (incluindo a pesquisa rápida adicional
na inclusão), lê de forma independente o estado `Disponibilizado` e verifica
que o documento consta do detalhe e que o destino persiste. O recibo de
disponibilização, o estado e o destino final permanecem iguais.

Na prévia e confirmação de disponibilização, a lista identifica o bloco e
publica os links; cadastro e detalhe comprovam destinos, documentos e estado;
a tela de disponibilização publica o formulário da ação. Depois do único POST,
a releitura consulta lista, cadastro e detalhe para conferir o efeito. Não há
GET removível sem perder a evidência que sustenta a prévia, o POST ou o estado
final. O aquecimento prévio deixa a jornada uma requisição mais cara que o
índice vazio porque seu custo excede a descoberta poupada na criação.

Evidências:

- [Bancada da jornada anti-IES](../../tests/aies_documento_cli/testes_bloco_disponibilizar_jornada.rs)
- [Reúso da lista na criação e confirmação de novidade](../../src/bloco_cli/tests_reuso.rs)
- [Derivação do formulário de criação](../../src/bloco_cli/criar.rs)
- [Formulário e releitura da disponibilização](../../src/bloco_cli/disponibilizar.rs)
- [Baseline focal da main](https://github.com/franklinbaldo/ies/actions/runs/48623473282)
- [Replay focal das três variantes](https://github.com/franklinbaldo/ies/actions/runs/48624686309)
