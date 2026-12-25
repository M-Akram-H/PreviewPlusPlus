//! How the letters of a text file are written. Most files are UTF-8. Older programs on Windows wrote
//! others, and some still do. Such a file stays what it is.

/// How each letter of a file is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    Utf8,
    /// Two bytes for a letter, the smaller part first or last.
    Utf16 {
        is_little: bool,
    },
    /// One byte for a letter: "ANSI" in Western Europe and America.
    Windows1252,
}

/// What the bytes from 0x80 to 0x9F stand for. The five that stand for nothing keep their number.
#[rustfmt::skip]
const WINDOWS: [char; 32] = [
    '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž', '\u{8f}',
    '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}', 'ž', 'Ÿ',
];

impl Encoding {
    /// `None` for files that are no text.
    pub fn of(bytes: &[u8]) -> Option<Self> {
        match bytes {
            [0xFF, 0xFE, ..] => return Some(Self::Utf16 { is_little: true }),
            [0xFE, 0xFF, ..] => return Some(Self::Utf16 { is_little: false }),
            _ => {}
        }
        // No text has these, but nearly every other file does.
        let is_foreign = |byte: &u8| matches!(byte, 0..=8 | 14..=26 | 28..=31);
        if std::str::from_utf8(bytes).is_ok() {
            return (!bytes.contains(&0)).then_some(Self::Utf8);
        }
        (!bytes.iter().any(is_foreign)).then_some(Self::Windows1252)
    }

    pub fn read(self, bytes: &[u8]) -> Option<String> {
        match self {
            Self::Utf8 => String::from_utf8(bytes.to_vec()).ok(),
            Self::Utf16 { is_little } => {
                let (pairs, rest) = bytes.as_chunks::<2>();
                let units = pairs
                    .iter()
                    .map(|pair| if is_little { u16::from_le_bytes(*pair) } else { u16::from_be_bytes(*pair) });
                rest.is_empty().then(|| char::decode_utf16(units).collect::<Result<_, _>>().ok()).flatten()
            }
            Self::Windows1252 => {
                let letter = |byte: &u8| match byte {
                    0x80..=0x9F => WINDOWS[usize::from(byte - 0x80)],
                    byte => char::from(*byte),
                };
                Some(bytes.iter().map(letter).collect())
            }
        }
    }

    /// A letter that cannot be written like this makes the whole file UTF-8.
    pub fn write(self, text: &str) -> Vec<u8> {
        match self {
            Self::Utf8 => text.as_bytes().to_vec(),
            Self::Utf16 { is_little } => text
                .encode_utf16()
                .flat_map(|unit| if is_little { unit.to_le_bytes() } else { unit.to_be_bytes() })
                .collect(),
            Self::Windows1252 => {
                let byte = |char: char| match u32::from(char) {
                    code @ (0..=0x7F | 0xA0..=0xFF) => u8::try_from(code).ok(),
                    _ => WINDOWS
                        .iter()
                        .position(|known| *known == char)
                        .and_then(|index| u8::try_from(index + 0x80).ok()),
                };
                text.chars().map(byte).collect::<Option<_>>().unwrap_or_else(|| text.as_bytes().to_vec())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_file_stays_as_it_is_written() {
        let files: [&[u8]; 6] =
            [b"plain", "grüße 😀".as_bytes(), b"gr\xfc\xdfe \x80 \x93a\x94", b"\xff\xfeA\0\n\0", b"\xfe\xff\0A", b""];
        for bytes in files {
            let encoding = Encoding::of(bytes).unwrap();
            assert_eq!(encoding.write(&encoding.read(bytes).unwrap()), bytes);
        }
        assert_eq!(Encoding::Windows1252.read(b"gr\xfc\xdfe \x80").unwrap(), "grüße €");
        assert_eq!(Encoding::Utf16 { is_little: true }.read(b"\xff\xfeA\0\n\0").unwrap(), "\u{feff}A\n");
    }

    #[test]
    fn new_letters_make_an_old_file_a_new_one() {
        assert_eq!(Encoding::Windows1252.write("ü"), b"\xfc");
        assert_eq!(Encoding::Windows1252.write("ü😀"), "ü😀".as_bytes());
    }

    #[test]
    fn other_files_are_no_text() {
        for bytes in [&b"\x89PNG\r\n\x1a\n"[..], b"\x7fELF\x02\x01\x01\0", b"MZ\x90\0\x03", b"a\0b"] {
            assert_eq!(Encoding::of(bytes), None, "{bytes:?}");
        }
        assert_eq!(Encoding::Utf16 { is_little: true }.read(b"\xff\xfeA"), None);
    }
}
