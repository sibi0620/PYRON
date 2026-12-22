#version 450

layout(push_constant) uniform PushConstants {
    mat4 viewProj;
    vec4 lightDir; // xyz = normalized direction *to* light, w = ambient strength
} pc;

// Per-vertex (unit cube with flat face normals)
layout(location = 0) in vec3 inPos;
layout(location = 1) in vec3 inNormal;

// Per-instance (80 bytes: mat4 model + vec4 color)
layout(location = 2) in vec4 inModel0;
layout(location = 3) in vec4 inModel1;
layout(location = 4) in vec4 inModel2;
layout(location = 5) in vec4 inModel3;
layout(location = 6) in vec4 inColor;

layout(location = 0) out vec3 fragNormal;
layout(location = 1) out vec4 fragColor;
layout(location = 2) out vec3 fragWorldPos;

void main() {
    mat4 model = mat4(inModel0, inModel1, inModel2, inModel3);
    vec4 worldPos = model * vec4(inPos, 1.0);
    gl_Position = pc.viewProj * worldPos;
    // Correct normal transform for uniform/non-uniform scale without rotation distortion
    mat3 normalMat = mat3(
        normalize(inModel0.xyz),
        normalize(inModel1.xyz),
        normalize(inModel2.xyz)
    );
    fragNormal = normalize(normalMat * inNormal);
    fragColor = inColor;
    fragWorldPos = worldPos.xyz;
}
