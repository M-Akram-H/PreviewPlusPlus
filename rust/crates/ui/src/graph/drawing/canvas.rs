//! Paints the shapes one after the other, as any browser can.

use super::{
    colors::{Rgb, css},
    halo::Halos,
    shapes::{Form, Shape},
};
use graph::Point;
use std::f64::consts::TAU;
use web_sys::CanvasRenderingContext2d;

#[derive(Default)]
pub struct Canvas {
    halos: Halos,
}

impl Canvas {
    pub fn paint(&self, pen: &CanvasRenderingContext2d, shapes: &[Shape]) {
        // Many neighbours have the same colour, and telling it to the browser takes time.
        let (mut filled, mut stroked): (Option<Rgb>, Option<Rgb>) = (None, None);
        for &Shape { form, color, strength } in shapes {
            pen.set_global_alpha(strength);
            match form {
                Form::Glow { center, radius } => {
                    self.halos.copy(pen, color, center.x - radius, center.y - radius, radius * 2.0);
                    continue;
                }
                Form::Line { from, to, .. } => {
                    pen.begin_path();
                    pen.move_to(from.x, from.y);
                    pen.line_to(to.x, to.y);
                }
                Form::Disc { center, radius } | Form::Ring { center, radius, .. } => circle(pen, center, radius),
            }
            if let Form::Line { width, .. } | Form::Ring { width, .. } = form {
                if stroked.replace(color) != Some(color) {
                    pen.set_stroke_style_str(&css(color));
                }
                pen.set_line_width(width);
                pen.stroke();
            } else {
                if filled.replace(color) != Some(color) {
                    pen.set_fill_style_str(&css(color));
                }
                pen.fill();
            }
        }
    }
}

fn circle(pen: &CanvasRenderingContext2d, center: Point, radius: f64) {
    pen.begin_path();
    let _ = pen.arc(center.x, center.y, radius, 0.0, TAU);
}
