use clap::{Parser, Subcommand, CommandFactory};
use clap_complete::{generate, Shell};
use local_ip_address::local_ip;
use std::io;

#[derive(Parser)]
#[command(name = "ip-helper")]
#[command(about = "A CLI tool to help with IP address operations")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    #[command(about = "Show your local IP address")]
    LocalIp,
    #[command(about = "Generate shell completions")]
    GenerateCompletions {
        #[arg(value_enum)]
        shell: Shell,
    },
}

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Commands::LocalIp => {
            match local_ip() {
                Ok(ip) => println!("{}", ip),
                Err(e) => {
                    eprintln!("Error getting local IP: {}", e);
                    std::process::exit(1);
                }
            }
        }
        Commands::GenerateCompletions { shell } => {
            let mut cmd = Cli::command();
            generate(*shell, &mut cmd, "ip-helper", &mut io::stdout());
        }
    }
}
