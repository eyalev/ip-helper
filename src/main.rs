use clap::{Parser, Subcommand, CommandFactory};
use clap_complete::{generate, Shell};
use local_ip_address::local_ip;
use std::io::{self, Write};
use std::fs;
use std::path::Path;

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
    #[command(about = "Install shell completions")]
    InstallCompletions {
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
        Commands::InstallCompletions { shell } => {
            install_completions(*shell);
        }
    }
}

fn install_completions(shell: Shell) {
    let home = match std::env::var("HOME") {
        Ok(home) => home,
        Err(_) => {
            eprintln!("Error: HOME environment variable not set");
            std::process::exit(1);
        }
    };

    let (completion_dir, filename) = match shell {
        Shell::Bash => (
            format!("{}/.local/share/bash-completion/completions", home),
            "ip-helper".to_string(),
        ),
        Shell::Zsh => (
            format!("{}/.zfunc", home),
            "_ip-helper".to_string(),
        ),
        Shell::Fish => (
            format!("{}/.config/fish/completions", home),
            "ip-helper.fish".to_string(),
        ),
        _ => {
            eprintln!("Shell completion installation not supported for {:?}", shell);
            eprintln!("Use 'generate-completions' instead and manually install the output.");
            std::process::exit(1);
        }
    };

    let completion_path = format!("{}/{}", completion_dir, filename);

    // Check if directory exists
    if !Path::new(&completion_dir).exists() {
        println!("Completion directory doesn't exist: {}", completion_dir);
        print!("Create directory? [y/N]: ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        
        if input.trim().to_lowercase() != "y" && input.trim().to_lowercase() != "yes" {
            println!("Installation cancelled.");
            return;
        }

        if let Err(e) = fs::create_dir_all(&completion_dir) {
            eprintln!("Error creating directory {}: {}", completion_dir, e);
            std::process::exit(1);
        }
        println!("Created directory: {}", completion_dir);
    }

    // Generate completions to file
    let mut cmd = Cli::command();
    let mut file = match fs::File::create(&completion_path) {
        Ok(file) => file,
        Err(e) => {
            eprintln!("Error creating completion file {}: {}", completion_path, e);
            std::process::exit(1);
        }
    };

    generate(shell, &mut cmd, "ip-helper", &mut file);
    
    println!("Installed {} completions to: {}", shell, completion_path);
    
    match shell {
        Shell::Bash => {
            println!("\nTo enable completions in your current session, run:");
            println!("  source {}", completion_path);
            println!("\nTo enable permanently, add this to your ~/.bashrc:");
            println!("  source {}", completion_path);
        }
        Shell::Zsh => {
            println!("\nTo enable completions, add ~/.zfunc to your fpath in ~/.zshrc:");
            println!("  fpath=(~/.zfunc $fpath)");
            println!("  autoload -U compinit && compinit");
        }
        Shell::Fish => {
            println!("\nFish completions are automatically loaded from ~/.config/fish/completions/");
            println!("Restart your shell or run: source ~/.config/fish/config.fish");
        }
        _ => {}
    }
}
