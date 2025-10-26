use sdl2::pixels::Color;
use sdl2::render::{Texture, TextureCreator};
use sdl2::ttf;
use sdl2::video::WindowContext;

/// Render `text` with `font_path` and `size` to an SDL texture using the provided TextureCreator.
/// Returns the created Texture on success or an error string.
///
/// Note: this helper creates a temporary TTF context and font for each call. If you render text
/// every frame and care about performance, keep a long-lived TTF context and Font and reuse them.
pub fn create_text_texture<'a>(
    tc: &'a TextureCreator<WindowContext>,
    font_path: &str,
    size: u16,
    text: &str,
    color: Color,
) -> Result<Texture<'a>, String> {
    // Initialize TTF (local context)
    let ttf_context = ttf::init().map_err(|e| e.to_string())?;
    // Load font
    let font = ttf_context
        .load_font(font_path, size)
        .map_err(|e| e.to_string())?;
    // Render blended (anti-aliased) surface
    let surface = font
        .render(text)
        .blended(color)
        .map_err(|e| e.to_string())?;
    // Create a texture from the surface
    let texture = tc
        .create_texture_from_surface(&surface)
        .map_err(|e| e.to_string())?;
    Ok(texture)
}
