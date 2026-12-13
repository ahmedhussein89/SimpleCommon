Series rules: ../RULES.md (read first)

# SimpleCommon

## What
- Shared crates for the Simple series apps. Extract only when two apps need it.

## Commands
- Build: `cargo check --workspace --all-features`
- Test: `cargo test --workspace --all-features`
- Lint: `cargo fmt --all --check && cargo clippy --workspace --all-targets --all-features -- -D warnings`

## Architecture
- simple-theme: Palette (DARK/LIGHT), ANSI16, space/font scales, `rgb()`; features `iced` and `ratatui` add color/theme adapters.

## Conventions
- No default features and no default deps; UI toolkits stay behind features.
- Palette values are 0xRRGGBB; DARK is the default look and must not change app visuals silently.
- Apps depend via `path = "../SimpleCommon/<crate>"`.
