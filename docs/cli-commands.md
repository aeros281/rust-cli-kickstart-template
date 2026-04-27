# CLI Commands

## Architecture

Each subcommand lives in `src/commands/<name>.rs` and implements the `Command` trait:

```rust
pub trait Command {
    fn run(&self, cfg: &Config) -> Result<()>;
}
```

`main.rs` matches on the `Commands` enum and calls `.run(&cfg)`.

## Adding a new subcommand

1. Create `src/commands/my_cmd.rs` with a public `Args` struct deriving `clap::Args` and implementing `Command`.
2. Add `pub mod my_cmd;` to `src/commands/mod.rs`.
3. Add a variant to the `Commands` enum in `main.rs`.
4. Add a match arm in `main.rs`.

## Built-in commands

### `show-config`

Prints the resolved `Config` struct (debug format). Useful for verifying which config file was loaded.

```
my-cli-app show-config
my-cli-app --config ./custom.toml show-config
```

### `hello`

Greets by name, reading the default from `config.app.name`.

```
my-cli-app hello
my-cli-app hello --name Alice
```

## Global flags

| Flag | Default | Description |
|------|---------|-------------|
| `--config <PATH>` | (auto) | Explicit config file path |
| `--log-level <LEVEL>` | `warn` | Tracing filter: error/warn/info/debug/trace |
