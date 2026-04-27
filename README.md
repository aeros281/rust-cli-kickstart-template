# {{ project_name }}

> {{ description }}

## Features

- `clap` subcommand structure with global `--config` and `--log-level` flags
- Multi-source config via `figment` (TOML/YAML/JSON + env vars)
- Structured logging with `tracing`
- Release automation: 8-target cross-compilation + git-cliff changelog via GitHub Actions

## Quick start

```
cargo run -- --help
cargo run -- hello
cargo run -- hello --name Alice
cargo run -- show-config
```

## Configuration

Config is auto-discovered from (highest priority last):

1. `$HOME/.config/{{ project_name }}/config.toml` (or `.yaml`/`.json`)
2. `./{{ project_name }}.toml` in the working directory
3. `APP_` environment variables (`APP_APP__NAME=Alice`)
4. `--config <path>` flag

Example `{{ project_name }}.toml`:

```toml
[app]
name = "Alice"
```

## Releasing

Push a tag matching `vX.Y.Z` — the GitHub Actions workflow handles the rest.
See [docs/releasing.md](docs/releasing.md) for the full process.

## License

{{ license }}
