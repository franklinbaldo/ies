//! O HTML versionado da minuta, sem extração de texto.
use super::versao::{self, FotoDaVersao};
use super::{
    ArvoreDoLote, ConteudoNaArvore, DocumentoNaArvoreAberto, EnvioDoProcesso, ErroDocumentoObter,
    FimDaLeitura, IndiceLocal, Instalacao, NoLido, PedidoDoDocumento, Rede, SessaoDoProcesso,
    SoArvore, abrir, ler_conteudo_na_arvore,
};

pub(crate) struct FotoParaEditar {
    pub(crate) foto: FotoDaVersao,
    pub(crate) alvo: DocumentoNaArvoreAberto,
}

pub(crate) fn obter_foto_para_editar<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoDocumento<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
) -> Result<FotoParaEditar, ErroDocumentoObter> {
    abrir(sessao, pedido, FotoEAlvo, indice, envio)
}

#[derive(Clone, Copy)]
struct FotoEAlvo;

impl FimDaLeitura for FotoEAlvo {
    type Lido = FotoParaEditar;

    fn concluir<V: EnvioDoProcesso>(
        self,
        contexto: &super::abertura::Contexto<'_>,
        rede: &mut Rede<'_, V>,
        lido: NoLido<'_>,
        numero: &str,
    ) -> Result<Self::Lido, ErroDocumentoObter> {
        let foto = ler_foto(&contexto.instalacao, rede, &lido, numero)?;
        let alvo = SoArvore(false).concluir(contexto, rede, lido, numero)?;
        Ok(FotoParaEditar { foto, alvo })
    }
}

pub(crate) fn obter_foto_atual_na_arvore<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoDocumento<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
    arvore: &ArvoreDoLote,
) -> Result<FotoDaVersao, ErroDocumentoObter> {
    super::lote::concluir_na_arvore_do_lote(sessao, pedido, indice, envio, arvore, SoFotoAtual)
}

#[derive(Clone, Copy)]
struct SoFotoAtual;

impl FimDaLeitura for SoFotoAtual {
    type Lido = FotoDaVersao;

    fn concluir<V: EnvioDoProcesso>(
        self,
        contexto: &super::abertura::Contexto<'_>,
        rede: &mut Rede<'_, V>,
        lido: NoLido<'_>,
        numero: &str,
    ) -> Result<Self::Lido, ErroDocumentoObter> {
        ler_foto(&contexto.instalacao, rede, &lido, numero)
    }
}

fn ler_foto<V: EnvioDoProcesso>(
    instalacao: &Instalacao,
    rede: &mut Rede<'_, V>,
    lido: &NoLido<'_>,
    numero: &str,
) -> Result<FotoDaVersao, ErroDocumentoObter> {
    let ConteudoNaArvore::Visualizar(conteudo) =
        ler_conteudo_na_arvore(instalacao, lido.html, &lido.no.id)?
    else {
        return Err(ErroDocumentoObter::ConteudoNaoPublicadoNaArvore {
            requisicoes: rede.requisicoes.total_u8(),
        });
    };
    let conferido = versao::NoConferido {
        instalacao,
        numero,
        html: lido.html,
        id_documento: &lido.no.id,
        id_procedimento: &lido.processo.id,
    };
    versao::ler_foto_atual(rede, &conferido, &conteudo)
}
