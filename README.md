# SimpleCommon

Shared code for the Simple series apps (see `docs/RULES.md`). Crates: `simple-theme` (palette, ANSI16, spacing and font scale, optional iced/ratatui adapters) and `simple-ui` (process CPU/RSS, `--budget` JSON report, window icon; feature `icon`; Material Symbols icon set; feature `icons`).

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

### Icons (feature `icons`)

One embedded, subsetted Material Symbols Outlined font (5 KB, Apache-2.0). Load it once, then use `icon(Icon::Play)` or `icon_sized(Icon::Play, 20.0)` (iced `Text`, `simple_theme::font::TITLE` by default):

```rust
iced::application(new, update, view).font(simple_ui::icons::FONT_BYTES)
// button(simple_ui::icons::icon(Icon::Play)).on_press(Msg::Play)
```

Glyph list, source, version and regeneration steps: `simple-ui/assets/README.md`; the enum is in `simple-ui/src/icons.rs`.

## Commands

- `cargo fmt --all --check`
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`
- `cargo test --workspace --all-features`
- `scripts/series-check.cmd` (or `python scripts/series_check.py`): static check of every repo against docs/RULES.md; exit 1 on FAIL.
