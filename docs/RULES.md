# Series Rules

## Scope
- Six personal-use Rust apps:
  - SimpleFilesystem (sfilesystem)
  - SimpleImageViewer (simage)
  - SimpleTerminal (sterminal)
  - SimpleVideoPlayer (svideo)
  - SimpleVideoRecording (srecord, srecord-gui)
  - SimpleVim (svim)
- Speed and usability beat everything. No one else is the audience.

## Toolchain
- Rust edition 2024, MSRV 1.92 (`rust-version`).
- `rust-toolchain.toml` with rustfmt and clippy.
- One `rustfmt.toml` with `edition = "2024"`.
- Lint: `unsafe_op_in_unsafe_fn = "warn"`.
- Windows and Linux (X11 and Wayland), built and tested natively.

## Layout
- Headless library plus thin binary.
- UI deps behind the `gui` feature. Filesystem is the exception (GUI-only).
- `core/` has zero OS or UI imports.
- `unsafe` only in `platform/` modules. Each block has a `// SAFETY:` comment.
- Package `simple-<name>` (hyphenated, e.g. `simple-image-viewer`). Lib `simple_<name>`.
- Binaries as listed in Scope. Filesystem keeps its `simplefs-*` workspace crate names.

## Speed
- Idle CPU 0%: repaint only on events.
- UI thread never blocks on IO or decode.
- Background workers are latest-wins with bounded channels.
- No per-frame allocation in hot paths.
- Shared release profile: `opt-level = 3`, `lto = "thin"`, `codegen-units = 1`, `strip = true`.
- Each README records measured numbers:
  - Cold start to first frame (target < 200 ms)
  - Input-to-paint (< 1 frame)
  - Idle CPU
  - Idle RSS

## Simplicity
- Standard library first.
- A new dependency needs a one-line reason in the PR or commit.
- Common crates use one version across repos: anyhow, clap, iced, image, tempfile, unicode-width.
- Shortcuts are marked `// ponytail: <ceiling> -> <upgrade path>`.
- Smallest diff. No speculative abstractions.
- Rule of two: extract shared code only when two apps need it. Migrate the second consumer in the same change.

## Quality gate
- `cargo fmt --check`
- `cargo clippy --all-targets -- -D warnings` (also with `--features gui`)
- `cargo test` (no display needed)
- No `#[allow]` without a comment saying why.

## UX (personal use)
- One shared palette and font scale (crate `simple-theme`). Dark by default.
- Same keys for same actions:
  - Esc or Q: close
  - F: fullscreen
  - Ctrl+O: open
  - Ctrl+Q: quit
  - Arrows: navigate
  - Ctrl+Z / Ctrl+Y: undo / redo, where applicable
- Toolbar actions use `simple_ui::icons` (icon + tooltip with label and key hint); text-only buttons are for rare actions.
- Status bar at the bottom. Errors go in the status bar, not modals.
- Confirm only destructive actions.
- CLI shape: `sX [path]`, with `--help` and `--version`.
- Settings as TOML at `<config dir>/SimpleSeries/<app>/settings.toml`.

## UI toolkit decision
- iced 0.14 for Filesystem, Recorder, Image Viewer, Video Player (spike done: `../../_spike/RESULTS.md`).
  - tiny-skia for Filesystem and Recorder.
  - wgpu for media apps, DX12 default on Windows.
- Terminal keeps its GL renderer.
- Vim stays a ratatui TUI.
- Terminal and Vim adopt only the shared palette.
- Shared repo `SimpleCommon` (`simple-theme` and `simple-ui` exist):
  - Sibling path dependency `../SimpleCommon/...`. CI checks out both repos side by side.
  - Crates: `simple-theme`, `simple-ui`, `simple-keymap`, `simple-media`.
  - Deferred on purpose (rule of two met, extraction pending the owner's decision): wgpu pipeline boilerplate shared by `video.rs` and `texture_view.rs`, the wake-channel glue.

## Docs
- Each repo has:
  - `README.md`
  - `ROADMAP.md` (the plan; tick boxes)
  - `CLAUDE.md` (at most 60 lines; sections: What / Commands / Architecture / Conventions; first line points to `../SimpleCommon/docs/RULES.md`)

## CI
- One template.
- Matrix: ubuntu and windows.
- Jobs: fmt check, clippy `-D warnings`, test, release build.
- Packaging jobs stay per-repo.
- A `v*` tag publishes a release.
