use super::SubmissaoDerivada;

/// Só nomes e destino sem consulta: `infra_hash`, `Referer` e valores
/// nunca aparecem em logs ou mensagens de teste.
impl fmt::Debug for SubmissaoDerivada {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SubmissaoDerivada")
            .field("metodo", &Self::METODO)
            .field(
                "destino",
                &format_args!("https://{}/{}", self.host, self.caminho),
            )
            .field("acao", &self.acao)
            .field("campos", &self.nomes)
            .field("valores", &"<redigido>")
            .field("referer", &"<redigido>")
            .field("efeito", &self.efeito)
            .finish_non_exhaustive()
    }
}

// O campo da caixa por marcador é publicado com o ID decimal da unidade.
fn oculto_reescrito(operacao: &OperacaoDeFormulario, nome: &str) -> bool {
    operacao.campos_ocultos_reescritos.contains(&nome)
        || (operacao
            .campos_ocultos_reescritos
            .contains(&"hdnIdMarcador*")
            && nome
                .strip_prefix("hdnIdMarcador")
                .is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())))
}

fn ordenar_campos<'c>(
    controles: &'c [Controle],
    operacao: &OperacaoDeFormulario,
    campos: &'c [(&'c str, &'c str)],
) -> Result<Vec<(&'c str, &'c str)>, ErroSubmissaoFormulario> {
    let criado = match operacao.envio {
        EnvioDoFormulario::SubmitPorScriptComCampoCriado(campo) => Some(campo),
        EnvioDoFormulario::BotaoDeEnvio(_)
        | EnvioDoFormulario::SubmitPorScript
        | EnvioDoFormulario::BotaoDesabilitadoPeloOnsubmit(_) => None,
    };
    for (i, (nome, _)) in campos.iter().enumerate() {
        let campo = (*nome).to_owned();
        if criado == Some(*nome) {
            if controles.iter().any(|c| c.nome() == *nome) {
                return Err(ErroSubmissaoFormulario::CampoCriadoPeloScriptJaPublicado { campo });
            }
            if campos.iter().take(i).any(|(anterior, _)| anterior == nome) {
                return Err(ErroSubmissaoFormulario::CampoInformadoMaisDeUmaVez { campo });
            }
            continue;
        }
        let oculto = oculto_reescrito(operacao, nome);
        let usuario = operacao.campos_usuario.iter().any(|permitido| {
            *permitido == *nome
                || permitido
                    .strip_suffix('*')
                    .is_some_and(|prefixo| nome.starts_with(prefixo))
        });
        if !oculto && !usuario {
            return Err(ErroSubmissaoFormulario::CampoForaDaListaDaOperacao { campo });
        }
        let publicados: Vec<_> = controles
            .iter()
            .filter(|c| match c {
                Controle::Oculto { nome: n, .. } => oculto && n == nome,
                Controle::Usuario(n) | Controle::SelecaoMultipla(n) => !oculto && n == nome,
                Controle::Botao { .. } => false,
            })
            .collect();
        if publicados.is_empty() {
            return Err(ErroSubmissaoFormulario::CampoNaoPublicadoPeloFormulario { campo });
        }
        // Só um `<select multiple>` (e nenhum outro controle de mesmo nome)
        // admite o nome repetido; os valores vêm da operação.
        let multipla = publicados
            .iter()
            .all(|c| matches!(c, Controle::SelecaoMultipla(_)));
        if !multipla && campos.iter().take(i).any(|(anterior, _)| anterior == nome) {
            return Err(ErroSubmissaoFormulario::CampoInformadoMaisDeUmaVez { campo });
        }
    }
    // Ordem do documento; um rádio com vários controles é emitido uma vez,
    // e os pares de um `select multiple` saem juntos na posição dele.
    let mut emitidos: Vec<&str> = Vec::new();
    let mut ordenados = Vec::new();
    for controle in controles {
        match controle {
            Controle::Oculto { nome, valor } => {
                // O valor reescrito pela regra da operação ocupa a posição servida.
                let reescrito = oculto_reescrito(operacao, nome)
                    .then(|| campos.iter().find(|(n, _)| n == nome))
                    .flatten();
                ordenados.push(
                    reescrito
                        .copied()
                        .unwrap_or((nome.as_str(), valor.as_str())),
                );
            }
            Controle::Botao { nome, valor } => ordenados.push((nome.as_str(), valor.as_str())),
            Controle::Usuario(nome) | Controle::SelecaoMultipla(nome)
                if !emitidos.contains(&nome.as_str()) =>
            {
                emitidos.push(nome);
                ordenados.extend(campos.iter().filter(|(n, _)| n == nome).copied());
            }
            Controle::Usuario(_) | Controle::SelecaoMultipla(_) => {}
        }
    }
    // `appendChild` antes do `submit()`: o campo criado é o último.
    if let Some(campo) = criado {
        ordenados.extend(campos.iter().filter(|(n, _)| *n == campo).copied());
    }
    Ok(ordenados)
}
