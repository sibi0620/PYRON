#version 450

layout(binding = 0) uniform sampler2D spriteTex;

layout(location = 0) in vec2 fragUv;
layout(location = 1) in vec4 fragColor;

layout(location = 0) out vec4 outColor;

void main() {
    vec4 tex = texture(spriteTex, fragUv);
    if (tex.a * fragColor.a <= 0.004) {
        discard;
    }
    outColor = tex * fragColor;
}
