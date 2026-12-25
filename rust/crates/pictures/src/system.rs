//! What Windows reads by itself. HEIC is among that once two extensions from the store are there, which
//! many computers come with.

use crate::PictureError;
use windows::{
    Graphics::Imaging::{
        BitmapAlphaMode, BitmapDecoder, BitmapEncoder, BitmapPixelFormat, BitmapTransform, ColorManagementMode,
        ExifOrientationMode,
    },
    Storage::Streams::{DataReader, DataWriter, InMemoryRandomAccessStream},
    core::{HRESULT, Result},
};

/// Nothing knows this kind of file (`WINCODEC_ERR_COMPONENTNOTFOUND`), or how the picture in it is
/// packed (`MF_E_TOPO_CODEC_NOT_FOUND`).
const MISSING: [HRESULT; 2] = [HRESULT(0x88982F50_u32.cast_signed()), HRESULT(0xC00D5212_u32.cast_signed())];

pub fn from_heic(picture: &[u8]) -> std::result::Result<Vec<u8>, PictureError> {
    to_jpeg(picture).map_err(|error| {
        if MISSING.contains(&error.code()) {
            PictureError::NoDecoder
        } else {
            PictureError::Unreadable(error.message())
        }
    })
}

fn to_jpeg(picture: &[u8]) -> Result<Vec<u8>> {
    let source = InMemoryRandomAccessStream::new()?;
    let writer = DataWriter::CreateDataWriter(&source)?;
    writer.WriteBytes(picture)?;
    writer.StoreAsync()?.join()?;
    // Otherwise the writer would close it.
    writer.DetachStream()?;
    source.Seek(0)?;
    let pixels = BitmapDecoder::CreateAsync(&source)?.join()?.GetSoftwareBitmapTransformedAsync(
        BitmapPixelFormat::Bgra8,
        BitmapAlphaMode::Ignore,
        &BitmapTransform::new()?,
        // Cameras note which way is up.
        ExifOrientationMode::RespectExifOrientation,
        ColorManagementMode::ColorManageToSRgb,
    )?;

    let target = InMemoryRandomAccessStream::new()?;
    let encoder = BitmapEncoder::CreateAsync(BitmapEncoder::JpegEncoderId()?, &target)?.join()?;
    encoder.SetSoftwareBitmap(&pixels.join()?)?;
    encoder.FlushAsync()?.join()?;
    let size = target.Size()? as u32;
    let reader = DataReader::CreateDataReader(&target.GetInputStreamAt(0)?)?;
    reader.LoadAsync(size)?.join()?;
    let mut jpeg = vec![0; size as usize];
    reader.ReadBytes(&mut jpeg)?;
    Ok(jpeg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageFormat, RgbImage, load_from_memory_with_format};
    use std::io::Cursor;

    /// Windows treats all pictures alike, and not every computer has the extensions for HEIC.
    #[test]
    fn what_windows_reads_becomes_a_picture_for_browsers() {
        let mut png = Vec::new();
        let picture = RgbImage::from_pixel(30, 20, image::Rgb([200, 10, 20]));
        picture.write_to(&mut Cursor::new(&mut png), ImageFormat::Png).unwrap();
        let jpeg = from_heic(&png).unwrap();
        let read = load_from_memory_with_format(&jpeg, ImageFormat::Jpeg).unwrap().into_rgb8();
        let is_close = |a: u8, b: u8| a.abs_diff(b) < 8;
        let [red, green, blue] = read.get_pixel(15, 10).0;
        assert_eq!(read.dimensions(), (30, 20));
        assert!(is_close(red, 200) && is_close(green, 10) && is_close(blue, 20), "{red} {green} {blue}");
        assert!(from_heic(b"no picture at all").is_err());
    }
}
