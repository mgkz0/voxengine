use crate::objects::{GO, collision::Collider};

pub struct Block {
    pub id: usize,
    pub obj: GO,
    pub collider: Option<Collider>,
}

impl Block {
    pub fn new(obj: GO, collider: Option<Collider>) -> Self {
        Self { obj, collider }
    }
}
