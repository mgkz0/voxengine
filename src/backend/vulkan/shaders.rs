pub mod vs {
    vulkano_shaders::shader! {
        ty: "vertex",
        src: "
#version 460

layout(location = 0) in vec3 pos;
layout(location = 1) in vec3 color;

layout(location = 0) out vec3 frag_color;

void main() {
    float ax = 0.5;
    float ay = 0.7;

    // Rotate X
    float y = pos.y * cos(ax) - pos.z * sin(ax);
    float z = pos.y * sin(ax) + pos.z * cos(ax);

    // Rotate Y
    float x = pos.x * cos(ay) + z * sin(ay);
    float z2 = -pos.x * sin(ay) + z * cos(ay);

    // Perspective
    float distance = 3.0;
    float scale = distance / (distance + z2);

    gl_Position = vec4(
        x * scale,
        y * scale,
        0.5,
        1.0
    );

    frag_color = color;
}
        ",
    }
}

pub mod fs {
    vulkano_shaders::shader! {
        ty: "fragment",
        src: "
            #version 460

layout(location = 0) in vec3 frag_color;
layout(location = 0) out vec4 out_color;

void main() {
    out_color = vec4(frag_color, 1.0);
}        ",
    }
}
