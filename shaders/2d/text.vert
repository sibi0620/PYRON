#version 450

layout(push_constant) uniform PushConstants {
    vec2 screenSize;
} pc;

// Per-instance textured glyph quad (48 bytes):
layout(location = 0) in vec4 inRect;  // x, y, w, h
layout(location = 1) in vec4 inUv;    // u0, v0, u1, v1
layout(location = 2) in vec4 inColor; // r, g, b, a

layout(location = 0) out vec2 fragUv;
layout(location = 1) out vec4 fragColor;

void main() {
    const vec2 corners[6] = vec2[](
        vec2(0.0, 0.0),
        vec2(1.0, 0.0),
        vec2(1.0, 1.0),
        vec2(0.0, 0.0),
        vec2(1.0, 1.0),
        vec2(0.0, 1.0)
    );
    vec2 c = corners[gl_VertexIndex];
    vec2 pos = inRect.xy + c * inRect.zw;
    vec2 ndc = (pos / max(pc.screenSize, vec2(1.0))) * 2.0 - 1.0;
    gl_Position = vec4(ndc, 0.0, 1.0);
    fragUv = mix(inUv.xy, inUv.zw, c);
    fragColor = inColor;
}
