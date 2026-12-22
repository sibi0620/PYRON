#version 450

layout(push_constant) uniform PushConstants {
    mat4 viewProj;
    vec4 lightDir; // xyz = normalized direction *to* light, w = ambient strength
} pc;

layout(location = 0) in vec3 fragNormal;
layout(location = 1) in vec4 fragColor;
layout(location = 2) in vec3 fragWorldPos;

layout(location = 0) out vec4 outColor;

void main() {
    vec3 n = normalize(fragNormal);
    vec3 l = normalize(pc.lightDir.xyz);
    float diff = max(dot(n, l), 0.0);
    // Subtle sky/ground hemisphere fill so back faces still read cleanly
    float hemi = n.y * 0.5 + 0.5;
    vec3 ambient = mix(vec3(0.14, 0.16, 0.22), vec3(0.32, 0.36, 0.44), hemi) * (pc.lightDir.w * 2.5);
    vec3 lit = fragColor.rgb * (ambient + diff * 0.85);
    outColor = vec4(clamp(lit, 0.0, 1.0), fragColor.a);
}
