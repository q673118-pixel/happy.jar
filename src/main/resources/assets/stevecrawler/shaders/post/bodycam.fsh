#version 330

uniform sampler2D InSampler;
uniform float GameTime;
in vec2 texCoord;
layout(std140) uniform SamplerInfo { vec2 OutSize; vec2 InSize; };
out vec4 fragColor;

float hash(vec2 p) {
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

void main() {
    vec2 uv = texCoord;
    vec2 centered = uv * 2.0 - 1.0;
    float edge = smoothstep(0.35, 1.35, length(centered));
    float aberration = 0.0012 * edge;
    vec2 redUv = clamp(uv + vec2(aberration, 0.0), 0.001, 0.999);
    vec2 blueUv = clamp(uv - vec2(aberration, 0.0), 0.001, 0.999);

    vec3 color = vec3(
        texture(InSampler, redUv).r,
        texture(InSampler, uv).g,
        texture(InSampler, blueUv).b
    );

    float grain = (hash(floor(uv * OutSize + GameTime * 97.0)) - 0.5) * 0.025;
    float vignette = 1.0 - edge * 0.22;
    float scanline = 0.985 + 0.015 * sin(uv.y * OutSize.y * 1.2);

    color = color * vignette * scanline + grain;
    fragColor = vec4(color, 1.0);
}
