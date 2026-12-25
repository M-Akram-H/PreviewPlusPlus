#version 300 es
precision highp float;

uniform vec3 view;

in vec2 at;
flat in float reach;
flat in vec3 shape;
flat in vec4 paint;
out vec4 result;

// Where the light begins, as a part of its reach. As in halo.rs, like its strengths.
const float START = 0.14;

float light(float share) {
    float far = clamp((share - START) / (1.0 - START), 0.0, 1.0);
    return far < 0.45 ? mix(1.0, 0.35, far / 0.45) : mix(0.35, 0.0, (far - 0.45) / 0.55);
}

void main() {
    float away = length(vec2(max(abs(at.x) - reach, 0.0), at.y));
    float inside = shape.z > 0.5 ? shape.y - abs(away - shape.x) : shape.x - away;
    // Pixels at the edge are covered in part.
    float share = shape.z > 1.5 ? light(away / shape.x) : clamp(inside * view.z + 0.5, 0.0, 1.0);
    float strength = paint.a * share;
    result = vec4(paint.rgb * strength, strength);
}
