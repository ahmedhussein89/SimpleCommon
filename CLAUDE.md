Series rules: docs/RULES.md (read first)

# SimpleCommon

## What
- Shared crates for the Simple series apps. Extract only when two apps need it.

## Commands
- Build: `cargo check --workspace --all-features`
- Test: `cargo test --workspace --all-features`
- Lint: `cargo fmt --all --check && cargo clippy --workspace --all-targets --all-features -- -D warnings`

## Architecture
- simple-theme: Palette (DARK/LIGHT), ANSI16, space/font scales, `rgb()`; features `iced` and `ratatui` add color/theme adapters.
- simple-ui: `platform` (process CPU time, peak RSS, `default_wgpu_backend()`; the only `unsafe`, with `// SAFETY:`), `budget` (`--budget` measuring: `REDRAWS`, `Mark`, `first_paint`, `Report::json`, `start(secs, reset, extras)`; apps add their own JSON fields between `first_paint_ms` and `redraws`), feature `icon` (`window_icon(png_bytes)`), feature `icons` (embedded Material Symbols subset: `Icon`, `icon`, `icon_sized`, `FONT_BYTES`, `FONT`).
- Used by SimpleVideoPlayer, SimpleImageViewer (platform, budget, icon) and SimpleVideoRecording (budget only).

## Next extraction candidate
- `SimpleVideoPlayer/src/video.rs` (310 lines) vs `SimpleImageViewer/src/texture_view.rs` (445): both are an iced `shader::Program` + `Pipeline` + `Primitive` over one wgpu textured quad (TriangleStrip, 4 vertices).
- Shared boilerplate (~90 lines each): shader module, bind group layout (uniform + texture + sampler), pipeline layout and pipeline, sampler, uniform buffer, texture create + `write_texture`, `draw(0..4, 0..1)`. Honest overlap: ~25-30% of video.rs, ~20% of texture_view.rs.
- Differs: viewer has tiles per `tile_layout`, a checker uniform, a nearest/linear choice and zoom/pan input; player has one texture, letterbox in the shader, frame-wake plumbing. WGSL and uniform structs differ.
- Verdict: a pipeline-builder helper (not a widget) could save ~70 lines per app; wait for a third consumer or real churn before extracting.

## Conventions
- No default features and no default deps; UI toolkits stay behind features.
- Palette values are 0xRRGGBB; DARK is the default look and must not change app visuals silently.
- Apps depend via `path = "../SimpleCommon/<crate>"`.
- Run `scripts/series-check.cmd` / `python scripts/series_check.py` to verify all repos against docs/RULES.md.
