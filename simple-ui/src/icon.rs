/// Decodes an embedded PNG (`include_bytes!`) into an iced window icon; `None` if it is invalid.
pub fn window_icon(png: &[u8]) -> Option<iced::window::Icon> {
    let img = image::load_from_memory(png).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    iced::window::icon::from_rgba(img.into_raw(), width, height).ok()
}

#[cfg(test)]
mod tests {
    #[test]
    fn rejects_garbage() {
        assert!(super::window_icon(b"not a png").is_none());
    }
}
