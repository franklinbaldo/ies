---
type: CommandContract
title: Disponibilizar bloco de assinatura ou reunião
description: Prévia e confirmação da disponibilização de bloco de assinatura ou reunião com releitura semântica
operation: bloco.disponibilizar
command: ies bloco disponibilizar BLOCO [--tipo assinatura|reuniao] [--confirmar]
effect: write
implementation: implemented
---

# ies bloco disponibilizar

Disponibiliza bloco de assinatura ou reunião no SEI real (ação inline `acaoDisponibilizar` em `frmBlocoLista` para `bloco_disponibilizar`, promovido em `origem_de_treinamento` após validação ao vivo em treinamento) e na bancada sintética (`https://sei.test/sei`, ação e formulário sintéticos para verificação multiunidade determinística). Blocos internos (`--tipo interno`) não admitem disponibilização e são recusados antes de mutar estado.

A lista completa do tipo (`assinatura` por padrão, ou `reuniao`) permite selecionar exatamente uma
identidade numérica, conservando a grafia lexical do identificador
publicado. A linha deve estar Gerado. O cadastro contém destinos
e o detalhe completo contém documentos ou processos; exigir ação única oferecida.
O estado do detalhe deriva da lista e não é segunda testemunha.

Sem --confirmar, apenas ler e derivar a submissão. Com confirmação,
enviar uma única submissão, exigir o aceite 302 sintético e reler
Controle, lista, cadastro e detalhe. Não navegar pelo Location,
não repetir POST. Só publicar sucesso quando a foto semântica muda
apenas o estado Gerado para Disponibilizado, preservando cadastro,
membros e anotações literais, e a ação disponibilizar desaparece.
O link Alterar remanescente permite leitura na bancada, não prova
de autorização de escrita real.

Na bancada multiunidade, uma rota configurada explicitamente antes da
criação associa o ID lexical de destino ao cenário receptor, sem deduzir
identidade pelo nome. Na confirmação, vínculos novos são materializados
na mesma transação da projeção; a prévia não os cria. Com rotas ou vínculos
configurados, cobertura parcial ou repetição de receptor é recusada.
Após cancelar e acrescentar destino, a redisponibilização conserva os
vínculos anteriores e materializa somente os ausentes. Sem rotas nem
vínculos mantém-se a bancada monounidade. O recibo confirma a releitura
Web da geradora, não a releitura independente de todas as receptoras.

JSON candidato: bloco (identidade lexical), unidade, antes ("Gerado"),
pretendido ("Disponibilizado"), disponibilizado (booleano).
Prévia: false; confirmação comprovada: true. A saída humana conserva
a identidade lexical e a unidade, inclusive na prévia sem POST.
Erro: saída 1 e sem recibo de sucesso, inclusive aceite inválido após
POST com efeito. Após tentativa de envio, preservar a causa original
(inclusive status HTTP saneado quando disponível), acrescentar aviso
de efeito incerto e orientar consulta antes de repetir. Falha de
confirmação não implica rollback.

E2E sintético: registrar resultado do binário Rust e foto SQLite
independente. Cassettes originais aplicáveis: registrar resultado do
replay separadamente. Transição PEN3 e live: NOT_RUN enquanto não
houver evidência/ensaio autorizado.
