# SimpleCommon

Shared code for the Simple series apps (see `docs/RULES.md`). Crates: `simple-theme` (palette, ANSI16, spacing and font scale, optional iced/ratatui adapters) and `simple-ui` (process CPU/RSS, `--budget` JSON report, window icon; feature `icon`).

## Rule

Code lives here only when two apps need it. Migrate the second consumer in the same change.

## Using it

Sibling checkout, path dependency in the app's `Cargo.toml`:

```toml
simple-theme = { path = "../SimpleCommon/simple-theme" }
simple-ui = { path = "../SimpleCommon/simple-ui", features = ["icon"] }
# with adapters:
simple-theme = { path = "../SimpleCommon/simple-theme", features = ["iced"] }   # or "ratatui"
```

App CI checks out both repos side by side.

## Commands

- `cargo fmt --all --check`
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`
- `cargo test --workspace --all-features`
- `scripts/series-check.cmd` (or `python scripts/series_check.py`): static check of every repo against docs/RULES.md; exit 1 on FAIL.
