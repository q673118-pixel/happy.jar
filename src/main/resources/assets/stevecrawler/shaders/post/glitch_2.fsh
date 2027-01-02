#version 330
uniform sampler2D InSampler;
uniform float GameTime;
in vec2 texCoord;
layout(std140) uniform SamplerInfo { vec2 OutSize; vec2 InSize; };
out vec4 fragColor;
float hash(float n) { return fract(sin(n * 91.7) * 47453.5453); }
void main() {
    vec2 uv = texCoord;
    float slice = floor(uv.y * 110.0);
    float noise = hash(slice + floor(GameTime * 71.0));
    float shift = (noise - 0.5) * step(0.9, noise) * 0.025;
    vec2 r = clamp(uv + vec2(shift + 0.003, 0.0), 0.001, 0.999);
    vec2 b = clamp(uv + vec2(shift - 0.003, 0.0), 0.001, 0.999);
    vec3 c = vec3(texture(InSampler, r).r, texture(InSampler, uv).g, texture(InSampler, b).b);
    float line = step(0.97, hash(slice * 2.0 + floor(GameTime * 44.0)));
    c = mix(c, vec3(0.03, 0.04, 0.05), line * 0.55);
    fragColor = vec4(c, 1.0);
}
