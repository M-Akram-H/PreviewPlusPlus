//! Reads text in scanned pages and photos.
//!
//! Recognition runs on this machine: in Tesseract, which all distributions package, and on Windows in
//! what the system brings along. Without them the app works as usual and simply does not offer OCR.

#[cfg(windows)]
mod system;
#[cfg(not(windows))]
mod tesseract;
#[cfg(not(windows))]
mod tsv;

pub use engine::is_available;

use model::pdf::TextLine;
#[cfg(windows)]
use system as engine;
#[cfg(not(windows))]
use tesseract as engine;

#[derive(Debug, thiserror::Error)]
pub enum OcrError {
    #[cfg_attr(
        not(windows),
        error(
            "Text recognition needs Tesseract. Install the package “tesseract”, which Ubuntu and Debian call “tesseract-ocr”"
        )
    )]
    #[cfg_attr(
        windows,
        error(
            "Windows has no language whose text it can recognise. Add one in Settings › Time & language › Language & region"
        )
    )]
    NotInstalled,
    #[error("Text recognition failed: {0}")]
    Failed(String),
}

/// Recognises text in an encoded image. `scale` is its pixels per point, so that
/// results come back in the page's own coordinates.
pub fn recognize(image: &[u8], scale: f64) -> Result<Vec<TextLine>, OcrError> {
    engine::read(image, scale, 72.0 * scale)
}

/// Recognises text in a picture of any size. The places are counted in its pixels.
pub fn recognize_picture(image: &[u8]) -> Result<Vec<TextLine>, OcrError> {
    engine::read(image, 1.0, 300.0)
}
