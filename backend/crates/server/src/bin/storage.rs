//! Maintains the records of stored files.
//!
//! Reads the same environment as the server, and is safe to run while it serves.
//!
//! ```sh
//! storage rebase --from <old base url>
//! ```

use std::fmt::Display;
use std::process;

use clap::{Parser, Subcommand};
use db::queries;
use server::config::Config;

#[derive(Parser)]
#[command(about = "Maintain the records of stored files")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Points stored files at `STORAGE_BASE_URL` after they moved to a new host.
    Rebase {
        /// Base URL the files were served from.
        #[arg(long)]
        from: String,
    },
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    let config =
        Config::from_env().unwrap_or_else(|error| fail(format!("invalid configuration: {error}")));

    match cli.command {
        Command::Rebase { from } => rebase(&config, &from).await,
    }
}

async fn rebase(config: &Config, old_base_url: &str) {
    let new_base_url = &config.storage_base_url;
    if old_base_url.trim_end_matches('/') == new_base_url.trim_end_matches('/') {
        println!("files are already served from {new_base_url}");
        return;
    }

    let pool = db::connect_existing(&config.database_url)
        .await
        .unwrap_or_else(|error| fail(format!("failed to connect to database: {error}")));
    let mut conn = pool
        .acquire()
        .await
        .unwrap_or_else(|error| fail(format!("failed to acquire connection: {error}")));
    let moved = queries::assets::rebase_storage_urls(&mut conn, old_base_url, new_base_url)
        .await
        .unwrap_or_else(|error| fail(error));

    if moved == 0 {
        println!("warning: no files are recorded under {old_base_url}");
    } else {
        println!("done: {moved} files now served from {new_base_url}");
    }
}

fn fail(message: impl Display) -> ! {
    eprintln!("error: {message}");
    process::exit(1);
}
