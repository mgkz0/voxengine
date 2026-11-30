use glam::{EulerRot, Mat4, Quat, Vec3};

pub struct Transform {
    pub pos: Vec3,
    pub rot: Vec3,
    pub scale: Vec3,
}

impl Transform {
    pub fn new(pos: Vec3) -> Self {
        Self {
            pos,
            rot: Vec3::ONE,
            scale: Vec3::ONE,
        }
    }

    pub fn rot_quat(&self) -> Quat {
        Quat::from_rotation_x(self.rot.x)
            * Quat::from_rotation_y(self.rot.y)
            * Quat::from_rotation_z(self.rot.z)
    }

    pub fn translate_matrix(&self) -> Mat4 {
        glam::Mat4::from_translation(self.pos)
    }

    pub fn rot_matix(&self) -> Mat4 {
        glam::Mat4::from_euler(EulerRot::XYZ, self.rot.x, self.rot.y, self.rot.z)
    }

    pub fn scale_matrix(&self) -> Mat4 {
        glam::Mat4::from_scale(self.scale)
    }

    pub fn matrix(&self) -> Mat4 {
        self.translate_matrix() * self.rot_matix() * self.scale_matrix()
    }
}
