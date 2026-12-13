---
type: CommandContract
title: Incluir documento interno em processos
operation: documento.incluir
command: ies documento incluir --processo NUP --processo NUP --tipo TIPO (--modelo NUMERO | --texto-padrao NOME) [--nivel publico|restrito] [--hipotese-legal ID#NOME] [--bloco NUMERO] [--confirmar]
effect: write
implementation: complete
---

# Incluir documento interno em processos

Informe pelo menos dois processos distintos da caixa da unidade (se o Controle
estiver na visão detalhada, a CLI troca para a visão resumida antes de selecionar),
o tipo publicado no cadastro e um texto inicial (`--modelo NUMERO` de documento
modelo ou `--texto-padrao NOME` resolvido via autocomplete). Opcionalmente,
informe `--nivel restrito --hipotese-legal ID#NOME` (padrão `publico`) e
`--bloco NUMERO` para incluir os documentos gerados em um bloco de assinatura
aberto oferecido em `selBloco` de `frmDocumentoGeracaoMultiplo`. A prévia
marca apenas os processos indicados e envia a seleção para abrir o formulário.
Ela confere os mesmos IDs no formulário, confere o bloco quando informado, resolve
consultas AJAX necessárias e prepara a geração sem enviar o POST criador. A saída
humana e o JSON identificam a unidade, a origem do texto (`modelo SEI` ou
`texto padrão`), o nível de acesso, o bloco (quando informado) e cada NUP de
destino, sem afirmar que a prévia criou documentos.

Com `--confirmar`, cria um documento público ou restrito em cada processo
do lote. O comando envia a geração uma vez (aceitando redirecionamento 302 para
`procedimento_controlar` ou, quando `--bloco` é informado, também para
`bloco_assinatura_listar`) e relê cada árvore. O resultado
confirmado inclui o ID e o número de cada documento novo. Quando faltar
a confirmação de alguma árvore ou o aceite da geração, a CLI sai com
código 1, mantém stdout vazio e informa `InclusaoMultiplaIncerta` no
stderr. Confira os processos antes de repetir.

Com `--json`, a primeira linha do erro inclui `InclusaoMultiplaIncerta: `
seguido de um objeto JSON. `documentos_observados` contém os documentos
novos encontrados nas árvores verificadas. `processos_sem_prova` lista
os NUPs cuja releitura ficou inconclusiva. A resposta também inclui
`resposta_post_reconhecida`, `identidades_distintas` nos documentos
observados e `requisicoes`. As observações individuais permanecem
disponíveis mesmo quando falta confirmar a geração inteira.

A gravação de [Goiás](../../cassettes/go/documento-incluir-go--fa4845e16ba9.md)
mostra as árvores-base, a caixa, a seleção, a geração e a releitura nos passos
28 a 34. A [UnB](../../cassettes/unb/documento-incluir-unb--cbaae321c0c1.md)
mostra a sequência equivalente nos passos 25 a 31. Validado ao vivo em
2026-12-12 e 2026-12-13 (incluindo `--bloco`) em `pen1`, `pen2`, `pen3`, `pen4`,
`ufrj` e `go` (`unb` `NOT_RUN`); uso em produção liberado.
