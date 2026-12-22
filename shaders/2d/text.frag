#version 450

layout(binding = 0) uniform sampler2D fontAtlas;

layout(location = 0) in vec2 fragUv;
layout(location = 1) in vec4 fragColor;

layout(location = 0) out vec4 outColor;

void main() {
    float alpha = texture(fontAtlas, fragUv).a;
    if (alpha <= 0.004) {
        discard;
    }
    outColor = vec4(fragColor.rgb, fragColor.a * alpha);
}
