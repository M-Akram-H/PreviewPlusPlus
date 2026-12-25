//! The documents.

use super::{Picture, TOO_MANY_TO_GLOW, shapes::Shapes};
use model::document::DocumentKind;

impl Picture<'_> {
    /// Dots that are on their way out.
    pub(super) fn leaving(&self, shapes: &mut Shapes) {
        let camera = self.stage.motion.camera;
        for dot in &self.stage.motion.leaving {
            let radius = dot.radius * (0.5 + 0.5 * dot.strength) * camera.zoom.clamp(0.55, 1.85);
            let (center, radius) = (camera.to_canvas(dot.place, self.paint.size), radius.max(2.0));
            let is_note = dot.is_missing || dot.kind == DocumentKind::Markdown;
            let color = if is_note { self.colors.dot } else { self.colors.attachment };
            if dot.is_missing {
                shapes.ring(center, radius, 1.2, color, 0.40 * dot.strength);
            } else {
                shapes.disc(center, radius, color, dot.strength);
            }
        }
    }

    pub(super) fn dots(&self, shapes: &mut Shapes) {
        // The focused one comes last, so that no crowd covers it.
        let others = (0..self.count()).filter(|index| self.focused != Some(*index));
        for index in others.chain(self.focused) {
            self.dot(index, shapes);
        }
    }

    fn dot(&self, index: usize, shapes: &mut Shapes) {
        let (stage, colors) = (self.stage, &self.colors);
        let node = &stage.snapshot.nodes[index];
        let (center, radius) = (stage.frame.centers[index], stage.frame.radii[index]);
        let (is_current, is_hovered) = (self.current == Some(index), stage.hovered == Some(index));
        let is_special = is_current || is_hovered;
        let halo = radius * if is_special { 3.2 } else { 2.5 };
        if !self.is_visible(center, halo) {
            return;
        }
        let stands_out = self.stands_out(index);
        let strength = self.strength_of(index);
        let color = if stands_out { colors.accent } else { colors.of(node) };

        let glows = colors.is_dark && self.count() <= TOO_MANY_TO_GLOW || self.focused == Some(index);
        if glows && !node.is_missing && strength > 0.20 {
            shapes.glow(center, halo, color, strength * if is_special { 0.42 } else { 0.25 });
        }
        if node.is_missing {
            shapes.ring(center, radius, 1.25, color, 0.40 * strength);
        } else {
            shapes.disc(center, radius, color, strength);
        }
        if let Some(pulse) = stage.motion.pulse.filter(|_| is_hovered) {
            shapes.ring(center, radius + 4.0 + 13.0 * pulse, 1.5, colors.accent, 0.6 * (1.0 - pulse));
        }
        if stands_out {
            let width = if is_current { 1.8 } else { 1.5 };
            shapes.ring(center, radius + 3.0, width, colors.accent, strength.max(0.55) * 0.85);
        }
    }
}
