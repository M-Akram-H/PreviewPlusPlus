use std::ops::Range;

/// Replaces `range` with `text` and selects `selection` afterwards.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Insertion {
    pub range: Range<usize>,
    pub text: String,
    pub selection: Range<usize>,
}
