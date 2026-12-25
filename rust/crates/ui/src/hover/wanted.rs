//! What the pointer asks for (Swift: FileRowHoverPresentation in FileHoverPreview.swift).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wanted {
    Nothing,
    /// The full name of a file in a list.
    Name,
    /// What is in there.
    Preview,
}

impl Wanted {
    pub const fn of(is_row: bool, has_ctrl: bool, is_dismissed: bool) -> Self {
        match (is_row, has_ctrl, is_dismissed) {
            (_, true, _) => Self::Preview,
            (true, false, false) => Self::Name,
            _ => Self::Nothing,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_puts_only_the_name_away() {
        assert_eq!(Wanted::of(true, false, false), Wanted::Name);
        assert_eq!(Wanted::of(true, false, true), Wanted::Nothing);
        assert_eq!(Wanted::of(true, true, true), Wanted::Preview);
    }

    #[test]
    fn links_have_their_name_in_the_text() {
        assert_eq!(Wanted::of(false, false, false), Wanted::Nothing);
        assert_eq!(Wanted::of(false, true, false), Wanted::Preview);
    }
}
