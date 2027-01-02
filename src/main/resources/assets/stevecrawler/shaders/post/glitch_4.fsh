#version 330
uniform sampler2D InSampler;
uniform float GameTime;
in vec2 texCoord;
layout(std140) uniform SamplerInfo { vec2 OutSize; vec2 InSize; };
out vec4 fragColor;
void main() {
    vec2 uv = texCoord;
    float wave = sin(uv.y * 75.0 + GameTime * 44.0) * 0.0025;
    float pulse = step(0.93, fract(GameTime * 17.0));
    vec2 shifted = clamp(uv + vec2(wave + pulse * 0.012, 0.0), 0.001, 0.999);
    vec3 c = texture(InSampler, shifted).rgb;
    c.r = texture(InSampler, clamp(shifted + vec2(0.004, 0.0), 0.001, 0.999)).r;
    c.b = texture(InSampler, clamp(shifted - vec2(0.004, 0.0), 0.001, 0.999)).b;
    float scan = 0.96 + 0.04 * sin(uv.y * 950.0 + GameTime * 65.0);
    fragColor = vec4(c * scan, 1.0);
}
