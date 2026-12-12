pub mod chunk;
pub mod column;
pub mod mc_tables;

use std::collections::HashMap;

use glam::Vec3;

use self::{chunk::Chunk, column::Column};
use crate::{
    objects::{block::Block, player::Player},
    world::chunk::{ChunkPos, LocalPos},
};

pub const COL_SIZE: u16 = 32;
pub const CHUNK_HEIGHT: u16 = 64;
pub const DEF_CHUNK_IDX: i16 = 0;
pub const DEF_RENDER_DISTANCE: u8 = 5;

// TODO
// 1. Add Mesh cubes terrain support & update chunks block representation
// 1. add chunk rendering
// 2. add dynamic chunk loading
// 3. cleanup world api & add base world gen
// 4. refactor renderer to support world rendering
pub struct World {
    pub spawn_pos: Vec3,
    pub player: Player,
    pub render_distance: u32,
    columns: HashMap<u64, Column>,
}

impl World {
    pub fn get_chunk(&self, chunk_pos: &ChunkPos) -> Option<&Chunk> {
        let Some(col) = self.columns.get(&chunk_pos.col_addr()) else {
            return None;
        };
        col.get(chunk_pos)
    }

    pub fn get_mut_chunk(&mut self, chunk_pos: &ChunkPos) -> Option<&mut Chunk> {
        let Some(col) = self.columns.get_mut(&chunk_pos.col_addr()) else {
            return None;
        };
        col.get_mut(chunk_pos)
    }

    pub fn set_block(&mut self, pos: &Vec3, block: &Block) {
        let chunk_pos = ChunkPos::from_world_pos(pos);
        let block_pos = LocalPos::from_world_pos(pos, false);
        let Some(chunk) = self.get_mut_chunk(&chunk_pos) else {
            return;
        };
        chunk.set_block(&block_pos, block);
    }

    pub fn generate(&self) {}
}
