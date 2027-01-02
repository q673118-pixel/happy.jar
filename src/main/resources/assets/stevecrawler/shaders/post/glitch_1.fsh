#version 330
uniform sampler2D InSampler;
uniform float GameTime;
in vec2 texCoord;
layout(std140) uniform SamplerInfo { vec2 OutSize; vec2 InSize; };
out vec4 fragColor;
float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
void main() {
    vec2 uv = texCoord;
    float bandId = floor(uv.y * 34.0 + GameTime * 29.0);
    float n = hash(vec2(bandId, floor(GameTime * 65.0)));
    float active = step(0.76, n);
    float shift = (n - 0.5) * 0.065 * active;
    vec2 displaced = clamp(uv + vec2(shift, 0.0), 0.001, 0.999);
    vec3 color = texture(InSampler, displaced).rgb;
    float flash = step(0.985, hash(vec2(floor(GameTime * 95.0), bandId)));
    color = mix(color, vec3(0.72, 0.86, 0.9), flash * 0.24);
    fragColor = vec4(color, 1.0);
}
