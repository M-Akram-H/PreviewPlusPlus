//! Drawing diagrams without knowing Mermaid.
//!
//! * `library` holds the diagrams and building blocks one can choose from, under names people know.
//! * `generate` turns a choice into Mermaid that fits the place where it goes: a new diagram among words, one
//!   more step in a diagram that is there already.
//! * `read` checks a diagram and says in plain words what is wrong with it. It also knows where the words are
//!   that one writes, for the Tab key.
//! * `note` finds the diagrams of a note, `kind` knows which kinds there are.

mod colors;
mod generate;
mod kind;
pub mod library;
mod note;
mod read;
mod steps;

pub use colors::colors;
pub use generate::{indent_of_next, insert};
pub use kind::Kind;
pub use note::{Diagram, diagram_at, diagrams};
pub use read::{Name, Reading, Verdict, check_note, read};
pub use steps::{next_place, previous_place};
