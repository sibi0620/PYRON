#version 450

layout(push_constant) uniform PushConstants {
    vec2 screenSize;
} pc;

// Per-instance attributes (32 bytes per rectangle):
// location 0: (x, y, w, h), location 1: (r, g, b, a)
layout(location = 0) in vec4 inRect;
layout(location = 1) in vec4 inColor;

layout(location = 0) out vec4 fragColor;

void main() {
    const vec2 corners[6] = vec2[](
        vec2(0.0, 0.0),
        vec2(1.0, 0.0),
        vec2(1.0, 1.0),
        vec2(0.0, 0.0),
        vec2(1.0, 1.0),
        vec2(0.0, 1.0)
    );
    vec2 pos = inRect.xy + corners[gl_VertexIndex] * inRect.zw;
    vec2 ndc = (pos / max(pc.screenSize, vec2(1.0))) * 2.0 - 1.0;
    gl_Position = vec4(ndc, 0.0, 1.0);
    fragColor = inColor;
}
