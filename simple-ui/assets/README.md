# Icon font

`MaterialSymbolsOutlined-subset.ttf` (5 KB) is embedded by `simple_ui::icons` (feature `icons`).

- Source: Material Symbols Outlined, https://github.com/google/material-design-icons, commit `10ecc14790612ca8fd164e3f4ffe9c16fc50d5b7`, `variablefont/MaterialSymbolsOutlined[FILL,GRAD,opsz,wght].ttf` (font version 2.978). Codepoints from the `.codepoints` file next to it.
- License: Apache-2.0 (`LICENSE-MaterialSymbols.txt`, `NOTICE`).
- Family name: `Material Symbols Outlined`.
- Glyphs (name, codepoint): play_arrow e037, pause e034, stop e047, skip_previous e045, skip_next e044, fast_forward e01f, fast_rewind e020, volume_up e050, volume_off e04f, fullscreen e5d0, fullscreen_exit e5d1, folder_open e2c8, chevron_left e5cb, chevron_right e5cc, zoom_in e8ff, zoom_out e900, rotate_left e419, rotate_right e41a, crop e3be, undo e166, redo e15a, save e161, close e5cd, settings e8b8, info e88e, fiber_manual_record e061, videocam e04b, screenshot_monitor ec08, delete e92e, content_copy e14d.

## Regenerate

In a scratch venv (`pip install fonttools brotli`):

```
fonttools varLib.instancer full.ttf FILL=0 GRAD=0 opsz=24 wght=400 -o inst.ttf
pyftsubset inst.ttf --unicodes=U+e037,U+e034,... --layout-features= --no-hinting --desubroutinize --name-IDs='*' --glyph-names --notdef-outline --output-file=MaterialSymbolsOutlined-subset.ttf
```

Adding an icon: add its codepoint here, in the `icons!` table in `src/icons.rs`, and re-run the subset.
