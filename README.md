# ip-helper

A simple CLI tool to get your local IP address.

## Installation

### From source

```bash
cargo install --git https://github.com/eyalev/ip-helper
```

### From release binaries

Download the latest binary from the [releases page](https://github.com/eyalev/ip-helper/releases).

## Usage

Get your local IP address:

```bash
ip-helper local-ip
```

### Shell Completions

Install shell completions for tab completion (recommended):

```bash
# Interactive installation with directory creation prompts
ip-helper install-completions bash
ip-helper install-completions zsh
ip-helper install-completions fish
```

Or generate completions manually:

```bash
# For bash
ip-helper generate-completions bash > ~/.local/share/bash-completion/completions/ip-helper

# For zsh  
ip-helper generate-completions zsh > ~/.zfunc/_ip-helper

# For fish
ip-helper generate-completions fish > ~/.config/fish/completions/ip-helper.fish
```

## Building from source

```bash
git clone https://github.com/eyalev/ip-helper
cd ip-helper
cargo build --release
```

The binary will be available at `target/release/ip-helper`.