//! `ies wizard [--perfil NOME] [--sem-rede]` (contracts/cli/wizard.md): cria
//! um perfil local em `~/.ies/<perfil>`. Grava a origem, a sessão vazia, as
//! credenciais **sem senha** e a configuração do `ies setup`, todos `0600` e em
//! criação exclusiva; a senha vai só para o cofre do sistema operacional
//! ([`crate::cofre`]). Nada é sobrescrito: perfil existente é recusa antes de
//! qualquer gravação. Na opção de outra instalação, consulta opcionalmente a
//! tela de login para listar os órgãos de `selOrgao` (desligável com
//! `--sem-rede`).
mod descoberta;
mod erro;

pub(crate) use erro::ErroWizard;

use crate::arquivo_privado::{self, FalhaDaGravacao, Politica};
#[cfg(test)]
use crate::cofre::ErroCofre;
use crate::cofre::{self, ChaveDoCofre};
use crate::configuracao::ArquivosDeAcesso;
use crate::credenciais_cli::{ErroCredenciais, ler_senha_sem_eco};
use crate::instalacao::Instalacao;
use clap::Args;
use serde_json::json;
use std::io::{self, BufRead, Write};
use std::path::{Component, Path, PathBuf};

#[derive(Debug, Args)]
pub(crate) struct WizardArgs {
    /// Nome do perfil: uma pasta em ~/.ies (padrão: o da instalação)
    #[arg(long, value_parser = nome_do_perfil)]
    perfil: Option<String>,
    /// Não consulta a tela de login para listar órgãos; pede a sigla manualmente
    #[arg(long)]
    sem_rede: bool,
}

/// Instalação pública de treinamento, com a conta que ela mesma publica
/// (docs/interfaces/credenciais-de-treinamento.md).
struct Predefinicao {
    perfil: &'static str,
    nome: &'static str,
    origem: &'static str,
    usuario: &'static str,
    senha: &'static str,
    orgao: &'static str,
}

const PREDEFINICOES: [Predefinicao; 4] = [
    Predefinicao {
        perfil: "unb",
        nome: "UnB 4.0.9 (treinamento)",
        origem: "https://sei.treinamento.unb.br/sei",
        usuario: "aluno1",
        senha: "aluno1",
        orgao: "UnB",
    },
    Predefinicao {
        perfil: "pen1",
        nome: "PEN1 5.0.4 / Tramita (homologação)",
        origem: "https://sei.orgao1.tramita.processoeletronico.gov.br/sei",
        usuario: "orgao1",
        senha: "orgao1",
        orgao: "ORGAO1",
    },
    Predefinicao {
        perfil: "go",
        nome: "Goiás 5.0.3 (treinamento)",
        origem: "https://seitreinamento.go.gov.br/sei",
        usuario: "aluno05",
        senha: "abc123456",
        orgao: "SEAD",
    },
    Predefinicao {
        perfil: "ufrj",
        nome: "UFRJ (testes)",
        origem: "https://teste.sei.tic.ufrj.br/sei",
        usuario: "servidor1",
        senha: "servidor1",
        orgao: "UFRJ",
    },
];

/// O que o assistente reuniu antes de gravar.
struct Respostas {
    instalacao: Instalacao,
    usuario: String,
    orgao: String,
    senha: String,
    perfil: String,
}

/// O perfil gravado (caminhos e serviço; nenhuma credencial).
#[derive(Debug)]
struct PerfilGravado {
    perfil: String,
    servico: String,
    config: PathBuf,
    credenciais: PathBuf,
    ativo_por_padrao: bool,
}

pub(crate) fn executar(args: &WizardArgs, json_mode: bool) -> anyhow::Result<()> {
    descoberta::configurar_console_utf8();
    let pasta_pessoal = std::env::home_dir()
        .filter(|pasta| pasta.is_absolute())
        .ok_or(ErroWizard::PastaPessoalDesconhecida)?;
    let descobrir = |instalacao: &Instalacao| {
        if args.sem_rede {
            Vec::new()
        } else {
            crate::sessao_login::descobrir_orgaos_no_login(instalacao)
        }
    };
    // Perguntas em stderr: stdout fica só com o resultado.
    let gravado = configurar_completo(
        &mut io::stdin().lock(),
        &mut io::stderr(),
        || ler_senha_sem_eco("Senha (não aparece ao digitar): "),
        &pasta_pessoal,
        args.perfil.as_deref(),
        args.sem_rede,
        descobrir,
        || {},
    )?;
    let config = gravado.config.display().to_string();
    let credenciais = gravado.credenciais.display().to_string();
    if json_mode {
        println!(
            "{}",
            json!({
                "perfil": gravado.perfil,
                "cofre": gravado.servico,
                "config_file": config,
                "credenciais_file": credenciais,
                "conexao": "nao_verificada",
            })
        );
    } else {
        let aviso_padrao = if gravado.ativo_por_padrao {
            "\nPerfil definido como padrão em ~/.ies/perfil-ativo: basta rodar `ies login`."
        } else {
            ""
        };
        println!(
            "IES: perfil '{}' criado; senha no cofre do sistema ({}); conexão ainda não verificada.{aviso_padrao}\n{}",
            gravado.perfil,
            gravado.servico,
            instrucoes_de_ativacao(&config, &credenciais)
        );
    }
    Ok(())
}

/// O que copiar no terminal para alternar entre perfis antes de `ies login`:
/// `export` POSIX, `$env:` do PowerShell e `set` do Prompt de Comando (cmd).
fn instrucoes_de_ativacao(config: &str, credenciais: &str) -> String {
    let posix = |valor: &str| format!("'{}'", valor.replace('\'', "'\\''"));
    let powershell = |valor: &str| format!("'{}'", valor.replace('\'', "''"));
    format!(
        "Para selecionar este perfil manualmente, no sh/bash/zsh:\n  \
         export IES_CONFIG_FILE={}\n  export IES_CREDENCIAIS_FILE={}\n\
         no PowerShell:\n  \
         $env:IES_CONFIG_FILE = {}\n  $env:IES_CREDENCIAIS_FILE = {}\n\
         no Prompt de Comando (cmd):\n  \
         set \"IES_CONFIG_FILE={}\"\n  set \"IES_CREDENCIAIS_FILE={}\"\n\
         e rode `ies login`.",
        posix(config),
        posix(credenciais),
        powershell(config),
        powershell(credenciais),
        config,
        credenciais
    )
}

/// Pergunta, confere o perfil e só então grava: o cofre é consultado
/// antes do disco; uma nova entrada é compensada em falha de gravação.
#[cfg(test)]
fn configurar(
    entrada: &mut impl BufRead,
    saida: &mut impl Write,
    ler_senha: impl FnOnce() -> Result<String, ErroCredenciais>,
    pasta_pessoal: &Path,
    perfil: Option<&str>,
) -> Result<PerfilGravado, ErroWizard> {
    configurar_apos_cofre(entrada, saida, ler_senha, pasta_pessoal, perfil, || {})
}

/// O gatilho permite testar falhas de disco após o sucesso do cofre fake,
/// sem mexer em permissões reais nem consultar o SEI.
#[cfg(test)]
fn configurar_apos_cofre(
    entrada: &mut impl BufRead,
    saida: &mut impl Write,
    ler_senha: impl FnOnce() -> Result<String, ErroCredenciais>,
    pasta_pessoal: &Path,
    perfil: Option<&str>,
    apos_cofre: impl FnOnce(),
) -> Result<PerfilGravado, ErroWizard> {
    configurar_completo(
        entrada,
        saida,
        ler_senha,
        pasta_pessoal,
        perfil,
        true,
        |_| Vec::new(),
        apos_cofre,
    )
}

#[allow(clippy::too_many_arguments)]
fn configurar_completo(
    entrada: &mut impl BufRead,
    saida: &mut impl Write,
    ler_senha: impl FnOnce() -> Result<String, ErroCredenciais>,
    pasta_pessoal: &Path,
    perfil: Option<&str>,
    sem_rede: bool,
    descobrir_orgaos: impl FnOnce(&Instalacao) -> Vec<String>,
    apos_cofre: impl FnOnce(),
) -> Result<PerfilGravado, ErroWizard> {
    let respostas = perguntar(
        entrada,
        saida,
        ler_senha,
        perfil,
        sem_rede,
        descobrir_orgaos,
    )?;
    let pasta = pasta_pessoal.join(".ies").join(&respostas.perfil);
    match std::fs::symlink_metadata(&pasta) {
        Ok(_) => return Err(ErroWizard::PerfilJaExiste),
        Err(erro) if erro.kind() == io::ErrorKind::NotFound => {}
        Err(erro) => return Err(ErroWizard::PerfilNaoConsultado(erro.kind())),
    }
    let chave = ChaveDoCofre::nova(&respostas.instalacao, &respostas.usuario);
    // A chave não inclui o perfil: outro perfil pode depender da mesma senha.
    // Reutilizar a mesma senha é seguro; trocar exige confirmação explícita.
    let mut substituir_confirmado = false;
    if let Some(atual) = cofre::obter(&chave)?
        && atual != respostas.senha
    {
        if confirmar_substituicao_do_cofre(entrada, saida, chave.servico(), &respostas.usuario)? {
            substituir_confirmado = true;
        } else {
            return Err(ErroWizard::CredencialCompartilhada);
        }
    }
    let _trava_do_cofre = cofre::travar_edicao(pasta_pessoal)?;
    let acao_cofre = match cofre::obter(&chave)? {
        Some(atual) if atual == respostas.senha => AcaoDoCofre::Reusar,
        Some(atual) if substituir_confirmado => AcaoDoCofre::Substituir(atual),
        Some(_) => return Err(ErroWizard::CredencialCompartilhada),
        None => AcaoDoCofre::Criar,
    };
    let novo = Politica::exclusiva().diretorio_do_ies();
    reservar_perfil(&pasta, novo)?;
    let mut cofre = EstadoDoCofre::Preexistente;
    let arquivos = ArquivosDeAcesso {
        url_controle: pasta.join("url-controle"),
        cookie: pasta.join("cookie"),
        origem: pasta.join("origem"),
    };
    let credenciais = pasta.join("credenciais");
    let config = pasta.join("ies-config.json");
    let origem = format!("{}\n", respostas.instalacao.url_base());
    let gravacao = (|| -> Result<(), ErroWizard> {
        match acao_cofre {
            AcaoDoCofre::Reusar => {}
            AcaoDoCofre::Criar => {
                cofre::salvar(&chave, &respostas.senha)?;
                cofre = EstadoDoCofre::CriadaNestaTentativa;
            }
            AcaoDoCofre::Substituir(anterior) => {
                cofre::salvar(&chave, &respostas.senha)?;
                cofre = EstadoDoCofre::Substituida { anterior };
            }
        }
        apos_cofre();
        arquivo_privado::gravar(&arquivos.origem, origem.as_bytes(), novo)?;
        // Sessão vazia: o primeiro `ies login` a grava.
        arquivo_privado::gravar(&arquivos.cookie, b"", novo)?;
        arquivo_privado::gravar(&arquivos.url_controle, b"", novo)?;
        let linhas = format!("usuario={}\norgao={}\n", respostas.usuario, respostas.orgao);
        arquivo_privado::gravar(&credenciais, linhas.as_bytes(), novo)?;
        crate::configuracao::salvar_arquivos_de_acesso(&config, &arquivos)?;
        Ok(())
    })();
    if let Err(erro) = gravacao {
        return Err(desfazer_falha(&pasta, &chave, cofre, erro));
    }
    let ativo_por_padrao =
        crate::configuracao::registrar_perfil_ativo_se_ausente(pasta_pessoal, &respostas.perfil);
    Ok(PerfilGravado {
        perfil: respostas.perfil,
        servico: chave.servico().to_owned(),
        config,
        credenciais,
        ativo_por_padrao,
    })
}

enum AcaoDoCofre {
    Reusar,
    Criar,
    Substituir(String),
}

enum EstadoDoCofre {
    Preexistente,
    CriadaNestaTentativa,
    Substituida { anterior: String },
}

fn confirmar_substituicao_do_cofre(
    entrada: &mut impl BufRead,
    saida: &mut impl Write,
    servico: &str,
    usuario: &str,
) -> Result<bool, ErroWizard> {
    let pergunta = format!(
        "Já existe outra senha salva no cofre ({servico}) para '{usuario}'.\n\
         Substituir a senha do cofre (afeta outros perfis deste host)? [s/N]: "
    );
    match responder(entrada, saida, &pergunta) {
        Ok(resposta) => {
            Ok(resposta.eq_ignore_ascii_case("s") || resposta.eq_ignore_ascii_case("sim"))
        }
        Err(ErroWizard::EntradaEncerrada) => Ok(false),
        Err(erro) => Err(erro),
    }
}

/// Uma execução só instala arquivos ou compensa falhas na pasta que criou.
fn reservar_perfil(pasta: &Path, politica: Politica) -> Result<(), ErroWizard> {
    arquivo_privado::conferir_diretorios(pasta, politica.criando_diretorios())?;
    #[cfg(unix)]
    let construtor = {
        use std::os::unix::fs::DirBuilderExt;
        let mut construtor = std::fs::DirBuilder::new();
        construtor.mode(0o700);
        construtor
    };
    #[cfg(not(unix))]
    let construtor = std::fs::DirBuilder::new();
    match construtor.create(pasta) {
        Ok(()) => Ok(()),
        Err(erro) if erro.kind() == io::ErrorKind::AlreadyExists => Err(ErroWizard::PerfilJaExiste),
        Err(erro) => Err(FalhaDaGravacao::CriacaoDoDiretorioFalhou(erro.kind()).into()),
    }
}

/// Desfaz apenas o que esta tentativa poderia ter criado. Uma entrada
/// preexistente do cofre nunca é excluída. Erros de compensação ficam
/// distintos do erro inicial, sem carregar senha ou conteúdo de arquivo.
fn desfazer_falha(
    pasta: &Path,
    chave: &ChaveDoCofre,
    cofre: EstadoDoCofre,
    original: ErroWizard,
) -> ErroWizard {
    let falha_cofre = match cofre {
        EstadoDoCofre::CriadaNestaTentativa => cofre::excluir(chave).err(),
        EstadoDoCofre::Substituida { anterior } => cofre::salvar(chave, &anterior).err(),
        EstadoDoCofre::Preexistente => None,
    };
    let falha_pasta = match std::fs::symlink_metadata(pasta) {
        Ok(info) if info.is_dir() && !info.file_type().is_symlink() => {
            std::fs::remove_dir_all(pasta).err().map(|erro| erro.kind())
        }
        // Não remover um alvo que apareceu como link ou não diretório.
        Ok(_) => Some(io::ErrorKind::AlreadyExists),
        Err(erro)
            if matches!(
                erro.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
            ) =>
        {
            None
        }
        Err(erro) => Some(erro.kind()),
    };
    if falha_cofre.is_some() || falha_pasta.is_some() {
        ErroWizard::RecuperacaoIncompleta {
            original: Box::new(original),
            cofre: falha_cofre,
            pasta: falha_pasta,
        }
    } else {
        original
    }
}

fn perguntar(
    entrada: &mut impl BufRead,
    saida: &mut impl Write,
    ler_senha: impl FnOnce() -> Result<String, ErroCredenciais>,
    perfil: Option<&str>,
    sem_rede: bool,
    descobrir_orgaos: impl FnOnce(&Instalacao) -> Vec<String>,
) -> Result<Respostas, ErroWizard> {
    let outra = PREDEFINICOES.len() + 1;
    let opcoes: Vec<String> = (1..)
        .zip(&PREDEFINICOES)
        .map(|(numero, predefinicao)| format!("  {numero}) {}\n", predefinicao.nome))
        .collect();
    let opcoes = opcoes.concat();
    let cabecalho = if sem_rede {
        "IES — novo perfil local (sem rede)"
    } else {
        "IES — novo perfil local"
    };
    let lista = format!(
        "{cabecalho}\nInstalação:\n{opcoes}  \
         {outra}) Outra instalação (URL, órgão, usuário e senha)\n"
    );
    let escolha = responder(
        entrada,
        saida,
        &format!("{lista}Opção [1-{outra}] ou URL da instalação: "),
    )?;
    let url_bruta = if descoberta::parece_url(&escolha) {
        escolha
    } else {
        let indice = escolha
            .parse::<usize>()
            .ok()
            .and_then(|numero| numero.checked_sub(1))
            .ok_or(ErroWizard::OpcaoInvalida)?;
        if let Some(p) = PREDEFINICOES.get(indice) {
            return Ok(Respostas {
                instalacao: Instalacao::interpretar(p.origem)
                    .ok_or(ErroWizard::OrigemNaoReconhecida)?,
                usuario: p.usuario.to_owned(),
                orgao: p.orgao.to_owned(),
                senha: p.senha.to_owned(),
                perfil: perfil.unwrap_or(p.perfil).to_owned(),
            });
        }
        if indice != PREDEFINICOES.len() {
            return Err(ErroWizard::OpcaoInvalida);
        }
        responder(
            entrada,
            saida,
            "URL base da instalação (ex.: https://sei.exemplo.gov.br/sei): ",
        )?
    };
    let url = descoberta::normalizar_url_instalacao(&url_bruta);
    let instalacao = Instalacao::interpretar(&url).ok_or(ErroWizard::OrigemNaoReconhecida)?;
    let orgaos = descobrir_orgaos(&instalacao);
    let orgao = descoberta::escolher_orgao(entrada, saida, &orgaos)?;
    let usuario = responder(entrada, saida, "Usuário: ")?;
    if usuario.is_empty() {
        return Err(ErroWizard::UsuarioVazio);
    }
    let perfil = if let Some(perfil) = perfil {
        perfil.to_owned()
    } else {
        let padrao = instalacao.host().to_owned();
        let nome = responder(entrada, saida, &format!("Nome do perfil [{padrao}]: "))?;
        if nome.is_empty() {
            padrao
        } else {
            nome_do_perfil(&nome).map_err(|_| ErroWizard::PerfilInvalido)?
        }
    };
    let senha = ler_senha()?;
    Ok(Respostas {
        instalacao,
        usuario,
        orgao,
        senha,
        perfil,
    })
}

/// Uma linha da entrada, aparada; fim da entrada é erro.
fn responder(
    entrada: &mut impl BufRead,
    saida: &mut impl Write,
    pergunta: &str,
) -> Result<String, ErroWizard> {
    // A pergunta é cortesia: falha ao escrevê-la não muda a resposta.
    let _ = write!(saida, "{pergunta}").and_then(|()| saida.flush());
    let mut linha = String::new();
    match entrada.read_line(&mut linha) {
        Ok(0) => Err(ErroWizard::EntradaEncerrada),
        Ok(_) => Ok(linha.trim().to_owned()),
        Err(erro) => Err(ErroWizard::EntradaIlegivel(erro)),
    }
}

/// Um único nome de pasta: sem separador, `.`, `..`, raiz ou prefixo.
fn nome_do_perfil(nome: &str) -> Result<String, String> {
    let mut partes = Path::new(nome).components();
    match (partes.next(), partes.next()) {
        (Some(Component::Normal(parte)), None)
            if parte == nome && !nome.contains(['/', '\\']) && !nome.starts_with('.') =>
        {
            Ok(nome.to_owned())
        }
        _ => Err("o perfil é um único nome de pasta, sem '/', '\\', '.' ou '..'".into()),
    }
}

#[cfg(test)]
#[path = "wizard_cli/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "wizard_cli/tests_ux.rs"]
mod tests_ux;
