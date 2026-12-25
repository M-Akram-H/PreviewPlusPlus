//! What the helpers for formulas and diagrams have in common.
//!
//! * `problem` is what they have to say about a text: what is wrong, where, and a change that solves it.
//! * `insertion` is a change they make for somebody who has chosen something.
//! * `similar` guesses which word was meant.

mod insertion;
mod problem;
mod similar;

pub use insertion::Insertion;
pub use problem::{Fix, Problem, Severity};
pub use similar::{closest, distance};
