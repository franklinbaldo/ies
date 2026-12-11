---
type: Guide
title: Estados por comando da CLI do IES
description: Pontos de entrada, evidências, vínculos e estados de operações em etapas
---

# Estados por comando da CLI do IES

Use este índice para localizar a transição a partir do comando executado.
As famílias vêm das [entradas da CLI](../../src/cli_entrada.rs). O
[contrato da CLI](../../contracts/cli.md) descreve a entrada e a saída
pública. A [matriz de capacidades](../matriz-derivacao-cli.md) registra
onde há leitura de cassette, ensaio sintético ou teste em treinamento.
O [inventário da superfície da CLI](inventario-de-estados-da-cli.md)
lista as entradas canônicas e encaminha para o fluxo correspondente.

| Entrada da CLI | Estado que determina a próxima ação | Mapa ou implementação |
| --- | --- | --- |
| `setup`, `wizard`, `credenciais` | Configuração local ausente ou gravada, pasta de perfil reservada e entrada do cofre presente ou ausente. Gravar configuração ainda deixa a conexão sem verificação. | [Configuração e cofre](estados-do-ies.md#fluxos-compartilhados) |
| `status`, `login`, `indice` | A evidência pode vir dos arquivos locais ou do Controle. O login pode reutilizar uma sessão ou publicar outra geração. O índice pode estar configurado, ainda sem abertura, disponível ou em falha terminal para a invocação. | [Sessão e persistência](estados-do-ies.md#fluxos-compartilhados) |
| `processo`, `documento` | A resolução identifica o alvo. A cobertura da árvore e o escopo confirmado determinam se a CLI pode ler, preparar uma mudança ou provar o efeito. | [Leituras](estados-das-leituras.md) · [Confirmações](estados-do-ies.md#evidência-que-fecha-a-transição) |
| `unidade`, `usuario` | A unidade ativa delimita ofertas e paginação. A escolha de uma unidade pode alterar a URL do Controle com a mesma sessão autenticada. | [Controle e paginação](estados-das-leituras.md) · [Troca de unidade](../../src/unidade_trocar.rs) |
| `base-conhecimento`, `texto-padrao`, `cadastro`, `assunto`, `contato` | A oferta do formulário determina os campos que a consulta pode usar. O texto digitado pode resolver uma identidade, listar candidatos ou encerrar com lista observada vazia. | [Catálogos](estados-dos-catalogos-e-do-acervo.md) · [Opções de cadastro](../../src/cadastro_cli.rs) |
| `bloco` | A caixa mostra o estado do bloco. Documentos, anotações e destinos podem ter mudanças próprias dentro do bloco. | [Estados do bloco](../../src/bloco_estado.rs) · [Bancada](estados-da-bancada.md) |
| `grupo-envio`, `grupo-bloco`, `grupo-email`, `grupo-contato`, `grupo-acompanhamento`, `marcador` | A criação parte de uma oferta do catálogo. Alterar ou retirar requer a identidade do item e a confirmação do resultado na releitura. | [Grupos e marcadores](estados-dos-catalogos-e-do-acervo.md#alterações-em-grupos-e-marcadores) |
| `esquema` | A resposta deriva dos subcomandos declarados no Clap. A consulta usa apenas a representação local da CLI. | [Geração do esquema](../../src/esquema_cli.rs) |

## Perfil, sessão e cofre

| Comando | Estados e evidência |
| --- | --- |
| `setup` | A conferência usa os caminhos absolutos e os metadados dos arquivos. O destino livre permite gravar a configuração por criação exclusiva. O recibo indica configuração gravada e conexão ainda sem verificação. [Configuração](../../contracts/cli/setup.md) |
| `wizard` | A edição do cofre e a criação da pasta têm etapas separadas. Se uma etapa falhar, a compensação usa os estados observados do cofre e da pasta antes de encerrar. [Assistente](../../contracts/cli/wizard.md) |
| `credenciais salvar` | A leitura da senha exige entrada de terminal sem eco. O cofre grava ou substitui a entrada para a instalação e o usuário. O recibo registra a gravação. [Credenciais](../../contracts/cli/credenciais.md) |
| `credenciais status` e `credenciais excluir` | A consulta distingue entrada presente, ausente ou erro de leitura. A exclusão confirma por releitura que a entrada ficou ausente e informa se já estava ausente. [Cofre](../../src/credenciais_cli.rs) |
| `status` | A opção escolhida seleciona configuração, metadados de arquivos, sessão local ou GET do Controle. A verificação local pode conferir a forma do par URL e cookie. A verificação Web acrescenta a resposta observada do Controle autenticado. [Diagnóstico](../../src/status_cli.rs) · [Controle Web](../../src/status_web.rs) |
| `login` | Sob a trava da sessão, um GET pode comprovar que a sessão gravada ainda vale. `--forcar` usa a rota de autenticação mesmo nesse perfil. A gravação da sessão instala um novo par URL e cookie e sua geração. [Login](../../contracts/cli/sessao-login.md) · [Conta, unidade e perfil](../decisoes/sessao-login.md#transições-de-conta-unidade-e-perfil) |
| `indice caminho` | O recibo mostra se o índice está configurado ou desligado. O caminho configurado pode apontar para um arquivo ainda ausente. A abertura do SQLite acontece sob demanda em outros comandos. [Caminho do índice](../../contracts/cli/indice-caminho.md) |

## Formulário, lista e histórico

| Jornada | Estados e evidência |
| --- | --- |
| `processo criar` | A validação local pode interromper a operação antes de chamar o transporte. A recusa explícita do SEI encerra a operação. Algumas respostas incertas permitem comparar os Gerados antes e depois, quando a cobertura e a identidade do candidato bastam para provar a criação. [Criação](../../src/processo_criar/fluxo.rs) |
| `processo enviar` | O fluxo distingue a falha de preparação da resposta obtida depois de chamar o transporte. O Controle relido verifica o efeito do envio no processo alvo. [Envio](../../src/processo_enviar/fluxo.rs) |
| `processo concluir` | A oferta determina se a escrita usa formulário ou GET mutador. Uma resposta ambígua pode ser reconciliada pela situação relida. Uma recusa explícita continua sendo recusa e conserva o resultado da verificação. [Conclusão](../../contracts/cli/processo-concluir.md) |
| `processo anotar` | O formulário distingue ausência observada de leitura inválida. Registrar exige ausência anterior. Retirar uma anotação já vazia encerra sem escrita. Após o POST, a CLI exige um redirecionamento válido e o texto esperado na releitura. Uma falha no POST conserva a causa e informa se o texto confere ou se a releitura falhou. [Anotação](../../contracts/cli/processo-anotar.md) · [Confirmação](../../src/processo_anotar.rs) |
| `processo andamento` | A prova compara o histórico anterior com a mesma visão relida. O novo registro precisa aparecer na posição esperada, com total acrescido e as linhas antigas preservadas. [Andamento](../../contracts/cli/processo-andamento.md) |
| `processo alterar` | Especificação, observação, tipo, nível de acesso, interessados e assuntos alteram campos diferentes do cadastro. A releitura compara o processo alvo e os campos esperados para a alteração solicitada. [Alteração cadastral](../../contracts/cli/processo-alterar.md) |
| `processo comentar` e `documento comentar` | Cada formulário e lista de comentários pertencem ao alvo correspondente. A confirmação procura o comentário novo no escopo de processo ou de documento. [Comentários de processo](../../contracts/cli/processo-comentarios.md) · [Comentários de documento](../../contracts/cli/documento-comentar.md) |
| `processo ciente` e `documento ciente` | A leitura pode encontrar ciência já registrada ou oferecer a ação. Novas atividades do processo e do documento são conferidas pela identidade na releitura. [Ciência do processo](../../contracts/cli/processo-ciente.md) · [Ciência documental](../../src/ciencia/documento.rs) |
| `processo ponto-de-controle` | A prévia lê o ponto atual e as opções publicadas. A confirmação confere o ponto associado ao mesmo processo na releitura. [Ponto de controle](../../src/processo_pontos_de_controle/alterar.rs) |
| `documento alterar` e `documento referencias` | Alterar metadados verifica o documento e o cadastro relido. Inventariar referências distingue o HTML local da resolução posterior no SEI. [Alteração](../../contracts/cli/documento-alterar.md) · [Referências](../../contracts/cli/documento-referencias.md) |

## Escritas com mais de uma etapa

| Jornada | Estado intermediário e condição para confirmação |
| --- | --- |
| `processo relacionar` | A adição resolve o destino pela consulta complementar e confere a origem no formulário antes do POST. A confirmação depende do aceite e da presença do destino na nova lista. A retirada verifica também a preservação dos demais vínculos. [Relacionamento](../../contracts/cli/processo-relacionar.md) |
| `processo anexar` | A consulta identifica o destino antes da escrita. Depois do aceite, a lista relida precisa conter esse ID e manter os anexados anteriores. [Anexação](../../src/processo_anexar/fluxo/escrita.rs) |
| `documento mover` | A CLI relê origem e destino. Confirma se o documento sai da origem, o vínculo aponta para o destino e o documento aparece no destino com a mesma identidade. Uma recusa explícita permanece erro. Se uma releitura falhar, o erro conserva a observação da outra. [Movimentação](../../contracts/cli/documento-mover.md) |
| `documento assinar` | A CLI registra as assinaturas anteriores ao POST. A releitura procura a nova assinatura no mesmo documento e observa a oferta de edição na barra. Se o SEI recusar a escrita, o erro conserva a recusa e as observações, mesmo quando encontra a assinatura esperada. [Assinatura](../../contracts/cli/documento-assinar.md) · [Confirmação](../../src/documento_assinar/fluxo.rs) |
| `documento cancelar` | A prévia confere a oferta de cancelamento e o campo de motivo. Depois de um único POST, a árvore relida precisa mostrar o mesmo documento cancelado com o motivo informado. Uma recusa explícita permanece erro e conserva o resultado da releitura. [Cancelamento](../../contracts/cli/documento-cancelar.md) · [Confirmação](../../src/documento_cancelar/fluxo.rs) |
| `documento agendar-publicacao` e `cancelar-publicacao` | Agendar parte da oferta na barra do documento e confirma, após o redirecionamento, uma única linha na lista relida com veículo, motivo, data e resumo pedidos. Cancelar pode reutilizar uma lista já oferecida ou navegar pela árvore e abrir a lista; após o POST, a árvore fresca precisa deixar de oferecer a lista e voltar a oferecer agendamento. Se a oferta reutilizada divergir, a CLI a descarta e navega de novo antes de qualquer POST. [Agendamento](../../contracts/evidencias/documento-agendar_publicacao.md) · [Cancelamento](../../contracts/evidencias/documento-cancelar_publicacao.md) |
| `documento criar` com cópia editável | A criação remota pode estar comprovada antes de preparar o arquivo local. Se a cópia falhar, `CriadoSemCopia` conserva o número SEI comprovado. [Criação e cópia](../../src/documento_criar_cli.rs) |
| `documento incluir` em vários processos | A prévia confere a seleção no formulário. Após chamar o transporte para o único POST, a CLI tenta reler cada destino. A confirmação exige um aceite e um documento novo por destino, com identidades distintas. Em caso de falha, o erro conserva os documentos observados e os destinos sem prova. [Inclusão pela caixa](../../contracts/cli/documento-incluir.md) |
| `documento incluir-externo` e `processo juntar` | Cada PDF é conferido, enviado temporariamente, cadastrado e relido na árvore. Ao interromper o lote, a CLI conserva os números já confirmados e indica quais itens chegaram à tentativa de upload e quais ficaram sem tentativa. [PDF externo](../../contracts/cli/documento-incluir-externo.md) · [Juntada](../../contracts/cli/processo-juntar.md) |
| `processo enviar` com limpeza separada | A remoção da anotação pode estar comprovada antes de tentar tramitar. Uma falha posterior pode deixar a anotação limpa e o envio sem confirmação. [Efeito parcial na tramitação](../../contracts/cli/processo-enviar.md) |

## Vínculos e conteúdo em blocos

| Jornada | Estados e evidência |
| --- | --- |
| `bloco criar` | A oferta de criação permite derivar a submissão. A resposta precisa identificar o bloco e a lista relida precisa confirmar o cadastro. [Criação](../../src/bloco_cli/criar.rs) |
| `bloco alterar` | Acrescentar um destino depende da unidade oferecida e da identidade do bloco. A confirmação compara os destinos do cadastro. [Destinos](../../src/bloco_cli/destinos/confirmacao.rs) |
| `bloco incluir` e `bloco retirar` | A inclusão distingue o alvo já presente da inclusão a realizar. A retirada confere se a associação saiu da lista relida. [Inclusão](../../contracts/cli/bloco-incluir.md) · [Retirada](../../contracts/cli/bloco-retirar.md) |
| `bloco anotar` | Texto igual ao anterior já satisfaz o pedido. Depois da mudança, a CLI confere a anotação na linha do documento e valida os demais itens. [Anotação no bloco](../../contracts/cli/bloco-anotar.md) |
| `bloco disponibilizar`, `cancelar-disponibilizacao`, `devolver`, `concluir`, `reabrir` e `excluir` | O estado do bloco, seu cadastro e a fila de cada unidade exigem provas próprias. [Transições verificadas](estados-do-ies.md#evidência-que-fecha-a-transição) |
