#version 450
layout (location = 0) in vec2 aPos;
layout (location = 1) in vec4 aColor;
layout (location = 2) in vec2 aUV;
layout (location = 0) out vec4 outColor;
layout (location = 1) out vec2 outUV;
void main() {
    // Screen pixels of a 1280x720 UI to Vulkan clip space.
    gl_Position = vec4(aPos / vec2(640.0, 360.0) - 1.0, 0.0, 1.0);
    outColor = aColor;
    outUV = aUV;
}
