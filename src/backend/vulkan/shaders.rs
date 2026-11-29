pub mod vs {
    vulkano_shaders::shader! {
        ty: "vertex",
        src: "
            #version 460

layout(location = 0) in vec3 position;

void main() {
    float ax = 0.5;
    float ay = 0.7;

    // Rotate around X
    float y = position.y * cos(ax) - position.z * sin(ax);
    float z = position.y * sin(ax) + position.z * cos(ax);

    // Rotate around Y
    float x2 = position.x * cos(ay) + z * sin(ay);
    float z2 = -position.x * sin(ay) + z * cos(ay);

    // Simple perspective
    float distance = 3.0;
    float scale = distance / (distance + z2);

    gl_Position = vec4(
        x2 * scale,
        y * scale,
        0.5,
        1.0
    );
}        ",
    }
}

pub mod fs {
    vulkano_shaders::shader! {
        ty: "fragment",
        src: "
            #version 460

            layout(location = 0) out vec4 f_color;

            void main() {
                f_color = vec4(1.0, 0.0, 0.0, 1.0);
            }
        ",
    }
}
