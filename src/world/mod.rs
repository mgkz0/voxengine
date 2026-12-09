pub mod chunk;
pub mod column;

use std::collections::HashMap;

use glam::Vec3;

use self::{
    chunk::Chunk,
    column::{ColPos, Column},
};
use crate::objects::{block::Block, player::Player};

pub const COL_SIZE: u16 = 32;
pub const CHUNK_HEIGHT: u16 = 64;
pub const DEF_CHUNK_IDX: i16 = 0;
pub const COL_AREA: u16 = COL_SIZE * COL_SIZE;
pub const DEF_RENDER_DISTANCE: u8 = 5;

pub struct World {
    pub player: Player,
    pub render_distance: u8,
    columns: HashMap<u64, Column>,
}

impl World {
    pub fn get_column(&self, world_pos: Vec3) -> Option<&Column> {
        let c_pos = ColPos::from_world_pos(world_pos);
        self.columns.get(&c_pos.idx())
    }

    pub fn get_chunk(&self, world_pos: Vec3) -> Option<&Chunk> {
        let Some(col) = self.get_column(world_pos) else {
            return None;
        };
        col.get(world_pos)
    }

    pub fn generate(&self, spawn_pos: Vec3) {}
}
