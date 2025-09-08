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

## Building from source

```bash
git clone https://github.com/eyalev/ip-helper
cd ip-helper
cargo build --release
```

The binary will be available at `target/release/ip-helper`.