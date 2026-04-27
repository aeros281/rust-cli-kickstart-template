# Configuration

Config is resolved by `src/config.rs` using [Figment](https://docs.rs/figment) with the following priority (lowest → highest):

1. Compiled-in defaults (`Config::default()`)
2. `$HOME/.config/my-cli-app/config.{toml,yaml,json}`
3. `./my-cli-app.{toml,yaml,json}` in the working directory
4. `APP_` environment variables (double-underscore for nesting: `APP_APP__NAME=foo`)
5. Explicit `--config <path>` flag

## Config struct

```rust
pub struct Config {
    pub app: AppConfig,
}

pub struct AppConfig {
    pub name: String,   // default: "world"
}
```

## Example config file (`my-cli-app.toml`)

```toml
[app]
name = "Alice"
```

## Renaming the binary

When you rename the binary from `my-cli-app`, update:
- `Cargo.toml` → `package.name`
- `src/config.rs` → the `dirs::home_dir()` path segment and the `./my-cli-app.*` filenames
- `releases.yml` → the `APP_NAME` variable
- This doc

## Adding config fields

1. Add the field to the relevant struct in `src/config.rs`.
2. Set a sensible default in `Config::default()` (or `#[serde(default)]`).
3. Update this doc.
