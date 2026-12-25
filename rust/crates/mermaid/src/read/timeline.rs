//! What happened when.

use super::Reader;

impl Reader<'_> {
    pub(super) fn timeline(&mut self) {
        for line in self.body() {
            match line.word().0 {
                "title" | "section" => self.place(line.rest()),
                "direction" => {}
                _ => {
                    for piece in self.split(line.range.clone(), ':') {
                        self.place(piece);
                    }
                }
            }
        }
    }
}
