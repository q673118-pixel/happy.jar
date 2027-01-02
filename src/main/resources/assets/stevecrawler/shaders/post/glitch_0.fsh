#version 330
uniform sampler2D InSampler;
uniform float GameTime;
in vec2 texCoord;
layout(std140) uniform SamplerInfo { vec2 OutSize; vec2 InSize; };
out vec4 fragColor;
float hash(float n) { return fract(sin(n) * 43758.5453); }
void main() {
    vec2 uv = texCoord;
    float row = floor(uv.y * 72.0 + GameTime * 37.0);
    float n = hash(row * 17.13 + floor(GameTime * 80.0));
    float band = step(0.82, n) * (n - 0.5) * 0.045;
    vec2 redUv = clamp(uv + vec2(band + 0.004, 0.0), 0.001, 0.999);
    vec2 blueUv = clamp(uv + vec2(band - 0.004, 0.0), 0.001, 0.999);
    vec3 color = vec3(texture(InSampler, redUv).r, texture(InSampler, uv).g, texture(InSampler, blueUv).b);
    float scan = 0.94 + 0.06 * step(0.5, fract(uv.y * 180.0 + GameTime * 24.0));
    fragColor = vec4(color * scan, 1.0);
}
