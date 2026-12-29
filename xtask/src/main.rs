use std::{fs, path::PathBuf};

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use rcgen::{CertificateParams, DistinguishedName, DnType, IsCa, Issuer, KeyPair};

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Ca {
        #[command(subcommand)]
        command: CaCommand,
    },

    Server {
        #[command(subcommand)]
        command: ServerCommand,
    },
}

#[derive(Subcommand)]
enum CaCommand {
    Generate {
        #[arg(default_value = "../certificates")]
        output: PathBuf,
    },
}

#[derive(Subcommand)]
enum ServerCommand {
    Generate {
        #[arg(default_value = "../certificates")]
        output: PathBuf,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Ca {
            command: CaCommand::Generate { output },
        } => generate_ca(output)?,

        Command::Server {
            command: ServerCommand::Generate { output },
        } => generate_server(output)?,
    }

    Ok(())
}

fn generate_ca(dir: PathBuf) -> Result<()> {
    fs::create_dir_all(&dir)?;

    let mut params = CertificateParams::new(vec![])?;

    params.is_ca = IsCa::Ca(rcgen::BasicConstraints::Unconstrained);

    params.distinguished_name = DistinguishedName::new();
    params
        .distinguished_name
        .push(DnType::CommonName, "Raum Origin CA");

    let key = KeyPair::generate()?;
    let cert = params.self_signed(&key)?;

    fs::write(dir.join("ca.crt"), cert.pem())?;
    fs::write(dir.join("ca_crt.der"), cert.der())?;
    fs::write(dir.join("ca.key"), key.serialize_pem())?;
    fs::write(dir.join("ca_key.der"), key.serialized_der())?;

    println!("Generated CA in {}", dir.display());

    Ok(())
}

fn generate_server(dir: PathBuf) -> Result<()> {
    let ca_cert_pem = fs::read_to_string(dir.join("ca.crt"))?;
    let ca_key_pem = fs::read_to_string(dir.join("ca.key"))?;

    let ca_key = KeyPair::from_pem(&ca_key_pem)?;

    let issuer = Issuer::from_ca_cert_pem(&ca_cert_pem, ca_key)?;

    let server_key = KeyPair::generate()?;

    let mut params = CertificateParams::new(vec!["localhost".into(), "127.0.0.1".into()])?;

    params.distinguished_name = DistinguishedName::new();
    params
        .distinguished_name
        .push(DnType::CommonName, "Raum Server");

    let cert = params.signed_by(&server_key, &issuer)?;

    fs::write(dir.join("server.crt"), cert.pem())?;
    fs::write(dir.join("server_crt.der"), cert.der())?;

    fs::write(dir.join("server.key"), server_key.serialize_pem())?;
    fs::write(dir.join("server_key.der"), server_key.serialized_der())?;

    Ok(())
}
