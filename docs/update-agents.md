# Updating AGENTS.md

After new commits land, keep `AGENTS.md` in sync so future agents start with accurate context.

## Steps

1. Find the hash stored in `AGENTS.md` under `last-synced-commit`.
2. Diff the repo since that commit:
   ```
   git diff <last-synced-commit> HEAD --stat
   ```
3. For each changed path, consult the domain map in `AGENTS.md` to find the relevant doc.
4. Read the changed files and update the corresponding doc in `docs/`.
5. Update `last-synced-commit` in `AGENTS.md` to `HEAD`.

## What to update

| Changed path | Action |
|---|---|
| `src/main.rs`, `src/commands/**` | Update `docs/cli-commands.md` |
| `src/config.rs` | Update `docs/configuration.md` |
| `log`/`tracing` calls | Update `docs/logging.md` |
| `.github/workflows/releases.yml`, `cliff.toml` | Update `docs/releasing.md` |
| `Cargo.toml` | Note new/removed deps in the relevant domain doc |

## What NOT to update

- Do not copy code into docs — link to files or describe intent.
- Do not update docs for whitespace-only or comment-only changes.
