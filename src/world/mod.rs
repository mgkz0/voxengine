pub mod chunk;
pub mod column;

use std::collections::HashMap;

use glam::{ISizeVec3, IVec3, Vec3};

use self::{chunk::Chunk, column::Column};
use crate::{
    objects::{block::Block, player::Player},
    world::chunk::{BlockPos, ChunkPos},
};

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
        let block_pos = BlockPos::from_world_pos(pos);
        let Some(chunk) = self.get_mut_chunk(&chunk_pos) else {
            return;
        };
        chunk.set(&block_pos, block);
    }

    pub fn generate(&self, spawn_pos: Vec3) {}
}
