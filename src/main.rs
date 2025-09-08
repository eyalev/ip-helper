use clap::{Parser, Subcommand};
use local_ip_address::local_ip;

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
    }
}
