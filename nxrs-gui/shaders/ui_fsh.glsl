#version 460

layout (location = 0) in vec4 inColor;
layout (location = 1) in vec2 inUV;

layout (location = 0) out vec4 outColor;

layout (binding = 0) uniform sampler2D uAtlas;

void main()
{
    float mask = texture(uAtlas, inUV).r;
    outColor = vec4(inColor.rgb, inColor.a * mask);
}
