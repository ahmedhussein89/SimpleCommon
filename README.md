# SimpleCommon

Shared code for the Simple series apps (see `../RULES.md`). Currently one crate: `simple-theme` (palette, ANSI16, spacing and font scale, optional iced/ratatui adapters).

## Rule

Code lives here only when two apps need it. Migrate the second consumer in the same change.

## Using it

Sibling checkout, path dependency in the app's `Cargo.toml`:

```toml
simple-theme = { path = "../SimpleCommon/simple-theme" }
# with adapters:
simple-theme = { path = "../SimpleCommon/simple-theme", features = ["iced"] }   # or "ratatui"
```

App CI checks out both repos side by side.

## Commands

- `cargo fmt --all --check`
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`
- `cargo test --workspace --all-features`
