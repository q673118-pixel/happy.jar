#version 330
uniform sampler2D InSampler;
uniform float GameTime;
in vec2 texCoord;
layout(std140) uniform SamplerInfo { vec2 OutSize; vec2 InSize; };
out vec4 fragColor;
float hash(vec2 p) { return fract(sin(dot(p, vec2(41.7, 289.3))) * 45758.5453); }
void main() {
    vec2 uv = texCoord;
    vec2 cell = floor(uv * vec2(36.0, 24.0));
    float n = hash(cell + floor(GameTime * 52.0));
    float gate = step(0.93, n);
    vec2 offset = vec2((n - 0.5) * 0.07 * gate, 0.0);
    vec3 c = texture(InSampler, clamp(uv + offset, 0.001, 0.999)).rgb;
    float tint = gate * 0.16;
    c = mix(c, vec3(c.b, c.r, c.g), tint);
    fragColor = vec4(c, 1.0);
}
