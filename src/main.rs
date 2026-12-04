pub mod api;
#[path = "../build-support/version.rs"]
mod build_version;
pub mod cmd;
pub mod core;
pub mod kit;

use std::path::PathBuf;
use std::{env, fs};

use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};
use sidecar::prelude::*;
use sidecar::repo::Repo;
use sidecar::{setup, version};

use crate::kit::config::Config;

#[derive(Parser)]
struct Cli {
    #[arg(long = "repo-root", value_name = "PATH")]
    repo_root: Option<PathBuf>,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    Config {
        #[command(subcommand)]
        command: cmd::config::Cmd,
    },
    Ipc {
        #[command(subcommand)]
        command: cmd::ipc::Cmd,
    },
    Run(cmd::run::RunArgs),
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = parse_cli();

    setup::setup_libs()?;
    version::init(*build_version::VERSION);

    let Cli { repo_root, command } = cli;
    let repo_root = resolve_repo_root(repo_root)?;

    let v = version::current();
    let repo = Repo::<Config>::new(repo_root, v.app_name).await?;

    match command {
        Some(Commands::Run(args)) => args.run(repo).await,
        Some(Commands::Config { command }) => cmd::config::run(command, repo).await,
        Some(Commands::Ipc { command }) => cmd::ipc::run(command, repo).await,
        None => {
            println!("{} {}", v.app_name, build_version::LONG_VERSION.as_str());

            Ok(())
        }
    }
}

fn parse_cli() -> Cli {
    let version = &*build_version::VERSION;

    let cli = Cli::command()
        .name(version.app_name)
        .version(version.version)
        .author(version.app_authors)
        .about(version.app_desc)
        .long_version(build_version::LONG_VERSION.as_str())
        .long_about(None);

    let matches = cli.get_matches();

    match Cli::from_arg_matches(&matches) {
        Ok(cli) => cli,
        Err(err) => err.exit(),
    }
}

fn resolve_repo_root(repo_root: Option<PathBuf>) -> Result<PathBuf> {
    let candidate = if let Some(repo_root) = repo_root {
        repo_root
    } else {
        env::current_dir().unwrap_or(PathBuf::from("./"))
    };

    fs::canonicalize(candidate).wrap_err("failed to canonicalize repo_root")
}
