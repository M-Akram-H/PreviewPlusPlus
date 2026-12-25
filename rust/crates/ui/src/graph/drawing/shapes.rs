//! What the graph is made of. Everything but the names is one of four shapes, so whoever paints them needs
//! to know nothing about notes and links.

use super::colors::Rgb;
use graph::Point;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub form: Form,
    pub color: Rgb,
    /// From 0, which nobody sees, to 1.
    pub strength: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Form {
    Line {
        from: Point,
        to: Point,
        width: f64,
    },
    Disc {
        center: Point,
        radius: f64,
    },
    Ring {
        center: Point,
        radius: f64,
        width: f64,
    },
    /// Soft light that ends at its radius.
    Glow {
        center: Point,
        radius: f64,
    },
}

/// In the order in which they are painted.
#[derive(Default)]
pub struct Shapes(Vec<Shape>);

impl Shapes {
    pub fn line(&mut self, (from, to): (Point, Point), width: f64, color: Rgb, strength: f64) {
        self.add(Form::Line { from, to, width }, color, strength);
    }

    pub fn disc(&mut self, center: Point, radius: f64, color: Rgb, strength: f64) {
        self.add(Form::Disc { center, radius }, color, strength);
    }

    pub fn ring(&mut self, center: Point, radius: f64, width: f64, color: Rgb, strength: f64) {
        self.add(Form::Ring { center, radius, width }, color, strength);
    }

    pub fn glow(&mut self, center: Point, radius: f64, color: Rgb, strength: f64) {
        self.add(Form::Glow { center, radius }, color, strength);
    }

    fn add(&mut self, form: Form, color: Rgb, strength: f64) {
        let strength = strength.clamp(0.0, 1.0);
        if strength > 0.0 {
            self.0.push(Shape { form, color, strength });
        }
    }

    pub fn all(&self) -> &[Shape] {
        &self.0
    }

    /// Keeps the room for the next picture, which needs about as much.
    pub fn clear(&mut self) {
        self.0.clear();
    }
}
