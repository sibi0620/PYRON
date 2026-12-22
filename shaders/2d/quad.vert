#version 450

layout(push_constant) uniform PushConstants {
    vec2 screenSize;
} pc;

layout(location = 0) in vec2 inPos;
layout(location = 1) in vec4 inColor;

layout(location = 0) out vec4 fragColor;

void main() {
    vec2 ndc = (inPos / max(pc.screenSize, vec2(1.0))) * 2.0 - 1.0;
    gl_Position = vec4(ndc, 0.0, 1.0);
    fragColor = inColor;
}
