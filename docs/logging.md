# Logging

The project uses [`tracing`](https://docs.rs/tracing) with a `tracing-subscriber` backend.

## Setup

`main.rs` initialises the subscriber once, before any command runs:

```rust
tracing_subscriber::fmt()
    .with_env_filter(
        tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| cli.log_level.parse().unwrap()),
    )
    .init();
```

The filter is controlled by (highest wins):
- `RUST_LOG` environment variable
- `--log-level` CLI flag (default: `warn`)

## Usage in commands

```rust
use tracing::{debug, info, warn, error};

debug!(key = value, "message");   // structured fields
info!("plain message");
```

Prefer structured fields over string interpolation — they're machine-readable and searchable.

## Log levels guide

| Level | Use for |
|-------|---------|
| `error` | Unrecoverable failures |
| `warn` | Recoverable problems, unexpected but handled |
| `info` | Key lifecycle events (start, complete, counts) |
| `debug` | Per-item progress, resolved values, branching decisions |
| `trace` | Very hot-path or verbose dumps |

## Spans

For operations that span multiple log lines, use `tracing::instrument`:

```rust
#[tracing::instrument(skip(cfg))]
fn my_operation(cfg: &Config) -> Result<()> {
    // all logs inside automatically carry the span context
}
```
