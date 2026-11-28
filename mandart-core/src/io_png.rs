//!
//! REQ: Follow the grid representation contract in ARCH.md.
//! REQ: Grid-to-image conversion MUST preserve row-major interpretation.
//! REQ: Output image dimensions MUST correspond to image_width × image_height.

use image::RgbImage;
use std::io;
use std::path::Path;

/// Saves an `RgbImage` as a PNG file.
pub fn save_image_to_png(image: &RgbImage, file_path: &str) -> io::Result<()> {
    image
        .save(&Path::new(file_path))
        .map_err(|e| io::Error::other(format!("Failed to save PNG: {}", e)))?;

    println!("PNG saved to `{}`", file_path);
    Ok(())
}
