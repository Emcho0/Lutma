# Lutma - environment manager of the future

## What is Lutma?

Lutma is not your typical single-purpose tool. It aims to install apps (locally or globally) and manage themes for your apps (select apps only, not every app is supported).

## Why Lutma?

There are tools that can do the same things as Lutma, but separately. You need to install a package manager first to add apps and development tools. Then, if you want to apply a theme, you either have to install it manually or use a specialised theme manager, which requires additional effort.

## Project philosophy
**It is just that simple:**
Extend `Lutma` your way - no need to install separate tools when the same functionality can be provided through Lutma's modules.

## Project goals

- Reduce the redundancy of installing multiple tools to achieve the same result as Lutma.
- Provide a high-quality user experience.

## Project anti-goals

Not yet formally defined, as Lutma is still in its early stages of development.

## Project status

Currently in the early stages of developing basic CLI commands.

### Currently works

- Adding and subtracting numbers — intentionally implemented as a simple proof of concept to explore Clap and its features.

### Planned

- Support for community modules
- Removable modules
- GUI support for easier access (it will include app ratings, user reviews and so much more)

### Not planned
- Adding complex modules that don't fit within the scope of this project

## Installation and usage

Installation and usage instructions will be available once the modules work as intended, rather than relying on mock implementations.

## Development

### Requirements

- [mise](https://mise.jdx.dev/) — manages the required development tools.

### Getting started

Clone the repository and install the required tools:

```bash
mise install
```

### Development tasks

| Command | Description |
| --- | --- |
| `just` | List available recipes |
| `just check` | Check the entire workspace |
| `just build` | Build the entire workspace |
| `just fmt` | Format Rust and TOML files |
| `just lint` | Lint Rust and TOML files |
| `just clean` | Clean build artifacts |

### Running the CLI

```bash
cargo run -p lutma-cli -- <arguments>
```

To display the available commands and arguments:

```bash
cargo run -p lutma-cli -- --help
```

