//! Shared palette and scales. Colors are `0xRRGGBB`.

pub struct Palette {
    pub bg: u32,
    pub surface: u32,
    pub fg: u32,
    pub muted: u32,
    pub accent: u32,
    pub selection: u32,
    pub warn: u32,
    pub error: u32,
}

/// Dark (default): SimpleVim "minimalist" colors.
pub const DARK: Palette = Palette {
    bg: 0x1C1C1C,
    surface: 0x262626,
    fg: 0xEEEEEE,
    muted: 0x8A8A8A,
    accent: 0x5FAFD7,
    selection: 0x4E4E4E,
    warn: 0xFFAF5F,
    error: 0xD75F5F,
};

pub const LIGHT: Palette = Palette {
    bg: 0xFAFAFA,
    surface: 0xEEEEEE,
    fg: 0x1C1C1C,
    muted: 0x5F5F5F,
    accent: 0x005F87,
    selection: 0xBCD7EA,
    warn: 0xAF5F00,
    error: 0xAF0000,
};

/// SimpleTerminal's default 16-color palette.
pub const ANSI16: [u32; 16] = [
    0x000000, 0xCD0000, 0x00CD00, 0xCDCD00, 0x0000EE, 0xCD00CD, 0x00CDCD, 0xE5E5E5, 0x7F7F7F,
    0xFF0000, 0x00FF00, 0xFFFF00, 0x5C5CFF, 0xFF00FF, 0x00FFFF, 0xFFFFFF,
];

pub mod space {
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 8.0;
    pub const MD: f32 = 12.0;
    pub const LG: f32 = 16.0;
}

pub mod font {
    pub const SMALL: f32 = 12.0;
    pub const BODY: f32 = 14.0;
    pub const TITLE: f32 = 18.0;
}

pub const fn rgb(c: u32) -> (u8, u8, u8) {
    ((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

#[cfg(feature = "iced")]
pub fn iced_color(rgb: u32) -> iced::Color {
    let (r, g, b) = self::rgb(rgb);
    iced::Color::from_rgb8(r, g, b)
}

#[cfg(feature = "iced")]
pub fn iced_theme(p: &Palette) -> iced::Theme {
    iced::Theme::custom(
        "Simple".to_string(),
        iced::theme::Palette {
            background: iced_color(p.bg),
            text: iced_color(p.fg),
            primary: iced_color(p.accent),
            success: iced_color(ANSI16[2]),
            warning: iced_color(p.warn),
            danger: iced_color(p.error),
        },
    )
}

#[cfg(feature = "ratatui")]
pub fn ratatui_color(rgb: u32) -> ratatui::style::Color {
    let (r, g, b) = self::rgb(rgb);
    ratatui::style::Color::Rgb(r, g, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lum(c: u32) -> f64 {
        let (r, g, b) = rgb(c);
        let f = |v: u8| {
            let v = f64::from(v) / 255.0;
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b)
    }

    fn contrast(a: u32, b: u32) -> f64 {
        let (x, y) = (lum(a), lum(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    #[test]
    fn ansi16_shape() {
        assert_eq!(ANSI16.len(), 16);
        assert_eq!(ANSI16[0], 0x000000);
        assert_eq!(ANSI16[15], 0xFFFFFF);
    }

    #[test]
    fn rgb_unpacks() {
        assert_eq!(rgb(0x123456), (0x12, 0x34, 0x56));
    }

    #[test]
    fn palettes_readable() {
        for p in [&DARK, &LIGHT] {
            assert_ne!(p.bg, p.fg);
            assert!(contrast(p.fg, p.bg) >= 4.5);
        }
    }

    #[cfg(feature = "iced")]
    #[test]
    fn iced_builds() {
        let _ = iced_theme(&DARK);
        let _ = iced_theme(&LIGHT);
        assert_eq!(iced_color(0xFF0000), iced::Color::from_rgb8(255, 0, 0));
    }

    #[cfg(feature = "ratatui")]
    #[test]
    fn ratatui_maps() {
        assert_eq!(
            ratatui_color(0x1C2E3F),
            ratatui::style::Color::Rgb(0x1C, 0x2E, 0x3F)
        );
    }
}
