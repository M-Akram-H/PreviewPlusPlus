//! Drawing diagrams without knowing Mermaid.
//!
//! What to write and what is wrong comes from the `mermaid` crate. This is what one sees of it:
//!
//! * `library` is the panel with all diagrams and building blocks.
//! * `keys` puts them into the note, and takes the cursor from one word to the next.
//! * `judge` asks Mermaid itself whether it can draw something. The marks and messages are those of formulas,
//!   see `math`.

mod judge;
mod keys;
mod library;

pub use judge::Judge;
pub use library::DiagramLibrary;
