# my-cli-app

> A Rust CLI kickstart template. Rename and extend as needed.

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

1. `$HOME/.config/my-cli-app/config.toml` (or `.yaml`/`.json`)
2. `./my-cli-app.toml` in the working directory
3. `APP_` environment variables (`APP_APP__NAME=Alice`)
4. `--config <path>` flag

Example `my-cli-app.toml`:

```toml
[app]
name = "Alice"
```

## Renaming this template

1. Replace all occurrences of `my-cli-app` and `my_cli_app` with your binary name.
2. Update `authors` and `description` in `Cargo.toml`.
3. Update `AGENTS.md` → set `last-synced-commit` to your first commit hash.
4. Delete or replace the `hello` command with your own.

## Releasing

Push a tag matching `vX.Y.Z` — the GitHub Actions workflow handles the rest.
See [docs/releasing.md](docs/releasing.md) for the full process.

## License

MIT
