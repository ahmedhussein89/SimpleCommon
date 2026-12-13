//! Material Symbols (Outlined, Apache-2.0) icon set: one subsetted font, see `assets/README.md`.
//!
//! Load the font once: `iced::application(..).font(simple_ui::icons::FONT_BYTES)`.
use iced::Font;
use iced::widget::{Text, text};

/// The embedded subset font (TTF).
pub const FONT_BYTES: &[u8] = include_bytes!("../assets/MaterialSymbolsOutlined-subset.ttf");

/// Family name of [`FONT_BYTES`].
pub const FONT: Font = Font::with_name("Material Symbols Outlined");

macro_rules! icons {
    ($($variant:ident = $cp:literal),+ $(,)?) => {
        /// One glyph of the embedded font.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Icon {
            $($variant),+
        }

        impl Icon {
            /// Every icon, in declaration order.
            pub const ALL: &'static [Icon] = &[$(Icon::$variant),+];

            /// The private-use codepoint of this glyph in [`FONT_BYTES`].
            pub const fn codepoint(self) -> char {
                match self {
                    $(Icon::$variant => $cp),+
                }
            }

            /// The same codepoint as a static string (no allocation when building a `Text`).
            const fn glyph(self) -> &'static str {
                match self {
                    $(Icon::$variant => concat!($cp)),+
                }
            }
        }
    };
}

icons! {
    Play = '\u{e037}',           // play_arrow
    Pause = '\u{e034}',          // pause
    Stop = '\u{e047}',           // stop
    SkipPrevious = '\u{e045}',   // skip_previous
    SkipNext = '\u{e044}',       // skip_next
    FastForward = '\u{e01f}',    // fast_forward
    FastRewind = '\u{e020}',     // fast_rewind
    VolumeUp = '\u{e050}',       // volume_up
    VolumeOff = '\u{e04f}',      // volume_off
    Fullscreen = '\u{e5d0}',     // fullscreen
    FullscreenExit = '\u{e5d1}', // fullscreen_exit
    FolderOpen = '\u{e2c8}',     // folder_open
    ChevronLeft = '\u{e5cb}',    // chevron_left
    ChevronRight = '\u{e5cc}',   // chevron_right
    ZoomIn = '\u{e8ff}',         // zoom_in
    ZoomOut = '\u{e900}',        // zoom_out
    RotateLeft = '\u{e419}',     // rotate_left
    RotateRight = '\u{e41a}',    // rotate_right
    Crop = '\u{e3be}',           // crop
    Undo = '\u{e166}',           // undo
    Redo = '\u{e15a}',           // redo
    Save = '\u{e161}',           // save
    Close = '\u{e5cd}',          // close
    Settings = '\u{e8b8}',       // settings
    Info = '\u{e88e}',           // info
    Record = '\u{e061}',         // fiber_manual_record
    Videocam = '\u{e04b}',       // videocam
    Screenshot = '\u{ec08}',     // screenshot_monitor
    Delete = '\u{e92e}',         // delete
    Copy = '\u{e14d}',           // content_copy
}

/// The icon as text at the title size (`simple_theme::font::TITLE`).
pub fn icon<'a>(i: Icon) -> Text<'a> {
    icon_sized(i, simple_theme::font::TITLE)
}

/// The icon as text at an explicit size in logical pixels.
pub fn icon_sized<'a>(i: Icon, size: f32) -> Text<'a> {
    text(i.glyph())
        .font(FONT)
        .size(size)
        .shaping(text::Shaping::Basic)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn font_is_embedded() {
        assert!(!FONT_BYTES.is_empty());
        assert!(FONT_BYTES.len() < 40 * 1024);
    }

    #[test]
    fn family_name_matches_font() {
        let face = ttf_parser::Face::parse(FONT_BYTES, 0).expect("valid font");
        let family = face
            .names()
            .into_iter()
            .find(|n| n.name_id == ttf_parser::name_id::FAMILY)
            .and_then(|n| n.to_string())
            .expect("family name");
        assert_eq!(
            FONT.family,
            iced::font::Family::Name("Material Symbols Outlined")
        );
        assert_eq!(family, "Material Symbols Outlined");
    }

    #[test]
    fn codepoints_unique_and_in_font() {
        let face = ttf_parser::Face::parse(FONT_BYTES, 0).expect("valid font");
        let mut seen = HashSet::new();
        for &i in Icon::ALL {
            let c = i.codepoint();
            assert!(seen.insert(c), "duplicate codepoint for {i:?}");
            assert!(
                face.glyph_index(c).is_some(),
                "{i:?} (U+{:04X}) missing from font",
                c as u32
            );
            assert_eq!(i.glyph(), c.to_string(), "{i:?} glyph string mismatch");
        }
    }
}
