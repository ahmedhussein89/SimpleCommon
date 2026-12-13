# Unification Plan

Rules: `RULES.md` (this folder). Spike output: `../../_spike\RESULTS.md`.

## Tasks

| # | Task | Goal | Done when | Model / effort |
|---|------|------|-----------|----------------|
| 0 | Write RULES, template, plan | Shared contract for all repos | `RULES.md`, `templates\CLAUDE.template.md`, `ROADMAP\UNIFY.md` exist and are reviewed | haiku / medium |
| 1 | Normalize each repo mechanically | Every repo matches RULES layout, names, toolchain, lints | Each repo passes fmt, clippy, test; names and layout match RULES (Filesystem: sonnet / high) | sonnet / medium |
| S | Spike iced vs egui (video, image) | Decide toolkit for video and image paths | Scratch crate in `../../_spike\`; `../../_spike\RESULTS.md` states winner per path with numbers | sonnet / high |
| 2 | Create SimpleCommon with simple-theme | One palette and font scale | `SimpleCommon` builds; simple-theme (plus build helper) used by every app; no local palette copies | sonnet / medium |
| 3 | Extract latest-wins worker (`sc-worker`-style) | One background worker pattern | Image Viewer decoder and Video Player thumbs use it; bounded, latest-wins; tests pass | sonnet / high |
| 4 | Extract simple-ui from Filesystem | Shared iced shell | Filesystem uses simple-ui; Recorder, Image Viewer, Video Player migrated (gated on spike) | sonnet / high |
| 5 | Extract settings, files, fuzzy | Remove duplicated config, FS, and matching code | `settings` (TOML), `files` (listing, natural sort, atomic save), `fuzzy` (nucleo) each have a second consumer migrated in the same change | sonnet / medium (each) |
| 6 | Add `scripts/perf-check` and `scripts/series-check` | Enforce speed and layout rules | `perf-check` reports cold start, idle CPU, RAM per app; `series-check` fails on any RULES violation | sonnet / medium |
| 7 | Series review against RULES | Find drift | Read-only report lists every RULES deviation per repo with file paths | sonnet / high |

## Shared crates

| Crate | Contents |
|-------|----------|
| simple-theme | Palette tokens, ANSI16, spacing; adapters for iced, egui, ratatui, RGB |
| simple-ui | iced shell: title, tool, and status bars; settings panel; icons; virtualized list; window icon; drop; dialogs |
| simple-keymap | Shared key bindings for the same-action keys in RULES |
| simple-media | GStreamer frame widget; thumbs strip |
| worker | Latest-wins worker with bounded channels |
| settings | TOML settings at `<config dir>/SimpleSeries/<app>/settings.toml` |
| files | Directory listing, natural sort, atomic save |
| fuzzy | Fuzzy matching (nucleo) |

## Not shared

- Terminal core
- Vim grammar
- GStreamer pipelines

## Decisions

- Sharing mechanism: sibling path dependency `../SimpleCommon/...`; CI checks out both repos side by side.
- SimpleFilesystem stays on iced.
- screenrec is renamed srecord.
- Settings are TOML.
