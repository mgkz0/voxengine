use glam::Vec3;

use crate::objects::{GO, collision::Collider};

// TODO ADD Block durability field to Block & BlockMeta
pub struct Block {
    pub id: u16,
    pub obj: GO,
    pub collider: Option<Collider>,
}

impl Block {
    pub fn new(id: u16, obj: GO, collider: Option<Collider>) -> Self {
        Self { id, obj, collider }
    }

    pub fn is_default(&self) -> bool {
        self.obj.rot.to_array() == [0.0, 0.0, 0.0] && self.obj.scale == Vec3::ONE
    }
}
