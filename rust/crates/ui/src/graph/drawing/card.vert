#version 300 es
// Each shape is a rectangle along the line from its start to its end. A dot starts where it ends.

// From and to, in pixels of the page.
layout(location = 0) in vec4 ends;
// The radius, half the width of a ring, and which form it is.
layout(location = 1) in vec3 form;
layout(location = 2) in vec4 color;

// How wide and high the page is, and how many dots of the screen make one of its pixels.
uniform vec3 view;

// Seen from the middle of the shape: along the line, and across it.
out vec2 at;
flat out float reach;
flat out vec3 shape;
flat out vec4 paint;

void main() {
    vec2 along = (ends.zw - ends.xy) / 2.0;
    reach = length(along);
    vec2 right = reach > 0.0 ? along / reach : vec2(1.0, 0.0);
    float around = form.x + form.y + 1.0;
    vec2 corner = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0;
    at = corner * vec2(reach + around, around);
    vec2 place = (ends.xy + ends.zw) / 2.0 + right * at.x + vec2(-right.y, right.x) * at.y;
    gl_Position = vec4(place.x / view.x * 2.0 - 1.0, 1.0 - place.y / view.y * 2.0, 0.0, 1.0);
    shape = form;
    paint = color;
}
