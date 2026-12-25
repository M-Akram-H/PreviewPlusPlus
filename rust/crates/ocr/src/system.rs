//! The text recognition of Windows. It reads the languages that the user has set up there.

use crate::OcrError;
use model::pdf::{Rect, TextLine, Word};
use std::sync::LazyLock;
use windows::{
    Graphics::Imaging::{
        BitmapAlphaMode, BitmapDecoder, BitmapPixelFormat, BitmapTransform, ColorManagementMode, ExifOrientationMode,
    },
    Media::Ocr::OcrEngine,
    Storage::Streams::{DataWriter, InMemoryRandomAccessStream},
    core::Result,
};

static IS_AVAILABLE: LazyLock<bool> = LazyLock::new(|| OcrEngine::TryCreateFromUserProfileLanguages().is_ok());

pub fn is_available() -> bool {
    *IS_AVAILABLE
}

/// It finds out by itself how large the letters are.
pub fn read(image: &[u8], scale: f64, _dpi: f64) -> std::result::Result<Vec<TextLine>, OcrError> {
    if !is_available() {
        return Err(OcrError::NotInstalled);
    }
    recognise(image, scale).map_err(|error| OcrError::Failed(error.message()))
}

fn recognise(image: &[u8], scale: f64) -> Result<Vec<TextLine>> {
    let stream = InMemoryRandomAccessStream::new()?;
    let writer = DataWriter::CreateDataWriter(&stream)?;
    writer.WriteBytes(image)?;
    writer.StoreAsync()?.join()?;
    // Otherwise the writer would close it.
    writer.DetachStream()?;
    stream.Seek(0)?;

    let picture = BitmapDecoder::CreateAsync(&stream)?.join()?;
    let (width, height) = (picture.PixelWidth()?, picture.PixelHeight()?);
    // Larger pictures are refused.
    let most = f64::from(OcrEngine::MaxImageDimension()?);
    let shrunk = (most / f64::from(width.max(height).max(1))).min(1.0);
    let smaller = BitmapTransform::new()?;
    smaller.SetScaledWidth((f64::from(width) * shrunk) as u32)?;
    smaller.SetScaledHeight((f64::from(height) * shrunk) as u32)?;
    let pixels = picture.GetSoftwareBitmapTransformedAsync(
        BitmapPixelFormat::Bgra8,
        BitmapAlphaMode::Premultiplied,
        &smaller,
        ExifOrientationMode::IgnoreExifOrientation,
        ColorManagementMode::DoNotColorManage,
    )?;
    let found = OcrEngine::TryCreateFromUserProfileLanguages()?.RecognizeAsync(&pixels.join()?)?.join()?;

    let scale = scale * shrunk;
    let mut lines = Vec::new();
    for line in found.Lines()? {
        let mut words = Vec::new();
        for word in line.Words()? {
            let place = word.BoundingRect()?;
            let [x, y, width, height] =
                [place.X, place.Y, place.Width, place.Height].map(|length| f64::from(length) / scale);
            words.push(Word { text: word.Text()?.to_string(), bounds: Rect { x, y, width, height } });
        }
        lines.push(TextLine { words });
    }
    Ok(lines)
}
