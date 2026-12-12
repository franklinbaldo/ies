//! #332 BDD-332-03/04: binário real → HTTPS local → anti-IES → SQLite → releitura.
//! Hipótese sintética; nunca comunica com uma instalação SEI.
#![cfg(unix)]

const ORIGEM: &str = "https://sei.test/sei";
const NUP: &str = "00001.000001/2026-01";
const CENARIO: &str = "bdd-332-binario";

#[path = "support/falha.rs"]
mod falha_cli;
use falha_cli::falha;

#[path = "aies_documento_criar_cli/fixture_tls.rs"]
mod fixture_tls;
use fixture_tls::{Pasta, identidade};

#[path = "aies_pdf_externo_cli/bancada.rs"]
mod bancada;
use bancada::pedido;

#[path = "aies_pdf_externo_cli/bancada_pdf.rs"]
mod bancada_pdf;
use bancada_pdf::{EntradaDeJuntada, Leitura, aceitar, preparar_banco, preparar_banco_com_numero};
use serde_json::Value;

#[path = "aies_pdf_externo_cli/runner.rs"]
mod runner;
use runner::{
    FalhaPrevia, ScratchPdf, executar, executar_bancada, executar_com_falha_previa, json,
};

#[path = "aies_pdf_externo_cli/singular.rs"]
mod singular;

#[path = "aies_pdf_externo_cli/lote.rs"]
mod lote;

#[path = "aies_pdf_externo_cli/exportacao.rs"]
mod exportacao;

#[path = "aies_pdf_externo_cli/teor.rs"]
mod teor;

#[path = "aies_pdf_externo_cli/reuso_juntada.rs"]
mod reuso_juntada;

#[path = "aies_pdf_externo_cli/medicoes_exportacao.rs"]
mod medicoes_exportacao;

#[path = "aies_pdf_externo_cli/acesso_restrito.rs"]
mod acesso_restrito;
