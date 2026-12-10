//! A file handed to the person, as sokkel-ui's `lib/download` hands one to the browser: saved where
//! a browser puts its downloads, under a name no file there has yet.

use std::path::PathBuf;

/// Saves `contents` as `name` in the person's Downloads folder (the temporary folder where there is
/// none), numbering it `name (2).csv` and on where a file has the name, as a browser numbers a second
/// download. Returns where it was saved.
pub fn download(name: &str, contents: impl AsRef<[u8]>) -> std::io::Result<PathBuf> {
    let folder = std::env::var_os("HOME")
        .map(|home| PathBuf::from(home).join("Downloads"))
        .filter(|path| path.is_dir())
        .unwrap_or_else(std::env::temp_dir);
    let (stem, extension) = match name.rfind('.') {
        Some(dot) if dot > 0 => (&name[..dot], &name[dot..]),
        _ => (name, ""),
    };
    let mut path = folder.join(name);
    let mut n = 1;
    while path.exists() {
        n += 1;
        path = folder.join(format!("{stem} ({n}){extension}"));
    }
    std::fs::write(&path, contents.as_ref())?;
    Ok(path)
}

/// A picture of `rect` (in points) as the window draws it on the next frame, saved as the PNG
/// `name` in the Downloads folder once it comes: a chart exported as sokkel-ui's charts export their
/// canvas, at the screen's own pixel density (egui draws nothing off screen to draw it again at
/// another).
pub fn download_picture(ctx: &egui::Context, rect: egui::Rect, name: impl Into<String>) {
    let name = name.into();
    let scale = ctx.pixels_per_point();
    ctx.request_screenshot(move |image| {
        let cut = image.region(&rect, Some(scale));
        if let Ok(bytes) = png_of(&cut) {
            let _ = download(&name, bytes);
        }
    });
    ctx.request_repaint();
}

/// An image as the bytes of a PNG, its pixels as they are.
pub fn png_of(image: &egui::ColorImage) -> std::io::Result<Vec<u8>> {
    let [width, height] = image.resolution();
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, width as u32, height as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().map_err(std::io::Error::other)?;
        let pixels: Vec<u8> = image.pixels().iter().flat_map(|pixel| pixel.to_array()).collect();
        writer.write_image_data(&pixels).map_err(std::io::Error::other)?;
    }
    Ok(bytes)
}
