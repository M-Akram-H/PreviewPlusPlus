//! Finds what is close to a point without looking at everything.

use crate::Point;
use std::{
    collections::HashMap,
    hash::{BuildHasherDefault, Hasher},
};

#[derive(Clone, Debug)]
pub struct Grid {
    cell: f64,
    cells: HashMap<(i64, i64), Vec<usize>, BuildHasherDefault<Mixer>>,
}

/// Tells cells apart, and nothing more. The usual hasher also withstands attacks, which costs more time than
/// all the rest here.
#[derive(Clone, Copy, Debug, Default)]
struct Mixer(u64);

impl Hasher for Mixer {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        bytes.iter().for_each(|byte| self.write_i64(i64::from(*byte)));
    }

    fn write_i64(&mut self, number: i64) {
        // Multiplying carries every bit upwards, and the map looks at both ends.
        let mixed = (self.0 ^ number as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        self.0 = mixed ^ (mixed >> 32);
    }
}

impl Grid {
    pub fn new(cell: f64) -> Self {
        Self { cell, cells: HashMap::default() }
    }

    pub fn fill(&mut self, places: &[Point]) {
        self.cells.clear();
        for (index, place) in places.iter().enumerate() {
            self.cells.entry(self.cell_of(*place)).or_default().push(index);
        }
    }

    fn cell_of(&self, place: Point) -> (i64, i64) {
        ((place.x / self.cell).floor() as i64, (place.y / self.cell).floor() as i64)
    }

    /// Everything in the cells up to `reach` away.
    pub fn near(&self, place: Point, reach: f64) -> impl Iterator<Item = usize> + '_ {
        let span = (reach / self.cell).ceil() as i64;
        let (x, y) = self.cell_of(place);
        let cells = (x - span..=x + span).flat_map(move |x| (y - span..=y + span).map(move |y| (x, y)));
        cells.filter_map(|cell| self.cells.get(&cell)).flatten().copied()
    }
}
