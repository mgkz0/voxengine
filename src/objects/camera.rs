use glam::{
    Mat4, Quat, Vec3,
    camera::rh::{proj, view},
};

const CAMERA_ROLL: f32 = 0.0;

pub enum MovementDir {
    Forward,
    Backward,
    Right,
    Left,
    Up,
    Down,
}

pub struct Camera {
    pub pos: Vec3,
    pub rot: Vec3,
    pub fov: f32,
    pub near: f32,
    pub far: f32,
    pub speed: f32,
    pub sens: f32,
}

impl Camera {
    pub fn new(pos: Vec3, speed: f32) -> Self {
        let rot = Vec3::new(0.0, -90.0_f32.to_radians(), CAMERA_ROLL);
        Self {
            pos,
            rot,
            fov: 70.0_f32.to_radians(),
            near: 0.1,
            far: 1000.0,
            speed,
            sens: 0.004,
        }
    }

    pub fn quat_rot(&self) -> Quat {
        Quat::from_rotation_y(self.rot.y)
            * Quat::from_rotation_x(self.rot.x)
            * Quat::from_rotation_z(self.rot.z)
    }

    pub fn forward(&self) -> Vec3 {
        let (sin_y, cos_y) = self.rot.y.sin_cos();
        let (sin_x, cos_x) = self.rot.x.sin_cos();
        Vec3::new(cos_y * cos_x, sin_x, sin_y * cos_x).normalize()
    }

    pub fn right(&self) -> Vec3 {
        self.forward().cross(Vec3::Y).normalize()
    }

    pub fn up(&self) -> Vec3 {
        self.right().cross(self.forward()).normalize()
    }

    pub fn cmove(&mut self, dir: MovementDir, dt: f32) {
        let v = self.speed * dt;
        match dir {
            MovementDir::Forward => self.pos += self.forward() * v,
            MovementDir::Backward => self.pos -= self.forward() * v,
            MovementDir::Right => self.pos += self.right() * v,
            MovementDir::Left => self.pos -= self.right() * v,
            MovementDir::Up => self.pos -= Vec3::Y * v,
            MovementDir::Down => self.pos += Vec3::Y * v,
        }
    }

    pub fn proj_matrix(&self, aspect_ratio: f32) -> Mat4 {
        let mut proj =
            proj::vulkan::perspective(self.fov, aspect_ratio, self.near, self.far);
        proj.y_axis.y *= -1.0;
        proj
    }

    pub fn view_matrix(&self) -> Mat4 {
        view::look_at_mat4(self.pos, self.pos + self.forward(), self.up())
    }

    pub fn rotate(&mut self, dx: f32, dy: f32) {
        self.rot.y += dx * self.sens;
        self.rot.x += dy * self.sens;
        let limit = 89.0_f32.to_radians();
        self.rot.x = self.rot.x.clamp(-limit, limit);
    }

}
