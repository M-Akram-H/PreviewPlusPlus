//! Lets the graphics card paint all shapes at once. With thousands of notes, telling them to a canvas one
//! by one takes longer than a picture may last.
//!
//! There is none in some computers, and in others the browser only pretends. Then `Card::new` is `None`, and
//! the canvas does the work, see `canvas.rs`. The same happens when the card stops in the middle.

use super::shapes::{Form, Shape};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{HtmlCanvasElement, WebGl2RenderingContext as Gl, WebGlProgram, WebGlUniformLocation};

/// Where each corner of a shape's rectangle is.
const CORNERS: &str = include_str!("card.vert");
/// How much of a shape covers a pixel.
const PIXELS: &str = include_str!("card.frag");
/// Four numbers for the ends, three for the form, four bytes for the colour.
const BYTES: usize = 32;
/// What engines call themselves that work without a graphics card.
const PRETENDERS: [&str; 5] = ["swiftshader", "llvmpipe", "softpipe", "software", "basic render"];
/// `UNMASKED_RENDERER_WEBGL`, of the extension that says which card it is.
const CARD_NAME: u32 = 0x9246;

pub struct Card {
    gl: Gl,
    canvas: HtmlCanvasElement,
    view: Option<WebGlUniformLocation>,
    /// What was sent last. It is kept for its room.
    bytes: Vec<u8>,
}

impl Card {
    pub fn new(canvas: &HtmlCanvasElement) -> Option<Self> {
        let wishes = js_sys::Object::new();
        for (name, value) in [("antialias", false), ("depth", false), ("failIfMajorPerformanceCaveat", true)] {
            js_sys::Reflect::set(&wishes, &name.into(), &value.into()).ok()?;
        }
        let gl: Gl = canvas.get_context_with_context_options("webgl2", &wishes).ok()??.dyn_into().ok()?;
        if is_pretender(&name_of(&gl)) {
            return None;
        }
        let program = program(&gl)?;
        gl.use_program(Some(&program));
        gl.bind_vertex_array(gl.create_vertex_array().as_ref());
        gl.bind_buffer(Gl::ARRAY_BUFFER, gl.create_buffer().as_ref());
        for (place, count, kind, start) in [(0, 4, Gl::FLOAT, 0), (1, 3, Gl::FLOAT, 16), (2, 4, Gl::UNSIGNED_BYTE, 28)]
        {
            gl.enable_vertex_attrib_array(place);
            gl.vertex_attrib_pointer_with_i32(place, count, kind, kind == Gl::UNSIGNED_BYTE, BYTES as i32, start);
            gl.vertex_attrib_divisor(place, 1);
        }
        gl.enable(Gl::BLEND);
        gl.blend_func(Gl::ONE, Gl::ONE_MINUS_SRC_ALPHA);
        let view = gl.get_uniform_location(&program, "view");
        Some(Self { gl, canvas: canvas.clone(), view, bytes: Vec::new() })
    }

    /// Returns whether it still works.
    pub fn paint(&mut self, shapes: &[Shape], size: (f64, f64), ratio: f64) -> bool {
        let gl = &self.gl;
        if gl.is_context_lost() {
            return false;
        }
        gl.viewport(0, 0, self.canvas.width() as i32, self.canvas.height() as i32);
        gl.clear(Gl::COLOR_BUFFER_BIT);
        gl.uniform3f(self.view.as_ref(), size.0 as f32, size.1 as f32, ratio as f32);
        self.bytes.clear();
        shapes.iter().for_each(|shape| write(shape, &mut self.bytes));
        gl.buffer_data_with_u8_array(Gl::ARRAY_BUFFER, &self.bytes, Gl::STREAM_DRAW);
        gl.draw_arrays_instanced(Gl::TRIANGLE_STRIP, 0, 4, shapes.len() as i32);
        true
    }
}

/// As `card.vert` reads it.
fn write(shape: &Shape, bytes: &mut Vec<u8>) {
    // A line is a disc that was pulled apart.
    let (from, to, radius, half_width, kind) = match shape.form {
        Form::Line { from, to, width } => (from, to, width / 2.0, 0.0, 0.0),
        Form::Disc { center, radius } => (center, center, radius, 0.0, 0.0),
        Form::Ring { center, radius, width } => (center, center, radius, width / 2.0, 1.0),
        Form::Glow { center, radius } => (center, center, radius, 0.0, 2.0),
    };
    for number in [from.x, from.y, to.x, to.y, radius, half_width, kind] {
        bytes.extend((number as f32).to_le_bytes());
    }
    let (red, green, blue) = shape.color;
    bytes.extend([red, green, blue, (shape.strength * 255.0).round() as u8]);
}

fn program(gl: &Gl) -> Option<WebGlProgram> {
    let program = gl.create_program()?;
    for (kind, source) in [(Gl::VERTEX_SHADER, CORNERS), (Gl::FRAGMENT_SHADER, PIXELS)] {
        let shader = gl.create_shader(kind)?;
        gl.shader_source(&shader, source);
        gl.compile_shader(&shader);
        gl.attach_shader(&program, &shader);
    }
    gl.link_program(&program);
    let is_linked = gl.get_program_parameter(&program, Gl::LINK_STATUS).is_truthy();
    is_linked.then_some(program)
}

fn name_of(gl: &Gl) -> String {
    let has_name = gl.get_extension("WEBGL_debug_renderer_info").is_ok_and(|extension| extension.is_some());
    let name = gl.get_parameter(if has_name { CARD_NAME } else { Gl::RENDERER });
    name.unwrap_or(JsValue::NULL).as_string().unwrap_or_default()
}

fn is_pretender(name: &str) -> bool {
    let name = name.to_lowercase();
    PRETENDERS.iter().any(|pretender| name.contains(pretender))
}

#[cfg(test)]
mod tests {
    use super::*;
    use graph::Point;

    #[test]
    fn knows_who_only_pretends_to_be_a_card() {
        for name in [
            "ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero)), SwiftShader driver)",
            "llvmpipe (LLVM 19.1.1, 256 bits)",
            "ANGLE (Microsoft, Microsoft Basic Render Driver Direct3D11 vs_5_0 ps_5_0, D3D11)",
        ] {
            assert!(is_pretender(name), "{name}");
        }
        for name in
            ["ANGLE (NVIDIA, NVIDIA GeForce RTX 3060 Direct3D11)", "Mesa Intel(R) UHD Graphics 620 (KBL GT2)", ""]
        {
            assert!(!is_pretender(name), "{name}");
        }
    }

    #[test]
    fn each_shape_takes_the_same_room() {
        let (a, b) = (Point::new(1.0, 2.0), Point::new(3.0, 4.0));
        let forms = [
            Form::Line { from: a, to: b, width: 3.0 },
            Form::Disc { center: a, radius: 5.0 },
            Form::Ring { center: a, radius: 5.0, width: 1.0 },
            Form::Glow { center: b, radius: 9.0 },
        ];
        let mut bytes = Vec::new();
        for form in forms {
            write(&Shape { form, color: (10, 20, 30), strength: 0.5 }, &mut bytes);
        }
        assert_eq!(bytes.len(), 4 * BYTES);
        let number = |at: usize| f32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
        assert_eq!([0, 4, 8, 12, 16, 20, 24].map(number), [1.0, 2.0, 3.0, 4.0, 1.5, 0.0, 0.0]);
        assert_eq!(bytes[28..32], [10, 20, 30, 128]);
        assert_eq!([16, 20, 24].map(|at| number(2 * BYTES + at)), [5.0, 0.5, 1.0]);
    }
}
