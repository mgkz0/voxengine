use std::collections::{HashMap, HashSet, VecDeque};

use glam::Vec3;

use crate::objects::player::Player;

pub const COL_SIZE: i32 = 32;
pub const CHUNK_HEIGHT: i32 = 64;
pub const DEF_CHUNK_IDX: i16 = 0;

fn spread(mut v: u64) -> u64 {
    v = (v | (v << 16)) & 0x0000_FFFF_0000_FFFF;
    v = (v | (v << 8))  & 0x00FF_00FF_00FF_00FF;
    v = (v | (v << 4))  & 0x0F0F_0F0F_0F0F_0F0F;
    v = (v | (v << 2))  & 0x3333_3333_3333_3333;
    v = (v | (v << 1))  & 0x5555_5555_5555_5555;
    v
}

pub struct World {
    pub player: Player,
    columns: HashMap<u64, Column>,
}


impl World {
    pub fn get_column(&self, world_pos: Vec3) -> Option<&Column> {
        let c_pos = ColPos::from_world_pos(world_pos);
        self.columns.get(&c_pos.idx())
    }

    pub fn get_chunk(&self, world_pos: Vec3) -> Option<&Chunk> {
        let Some(col) = self.get_column(world_pos) else {return None};
        let idx = world_pos.z.trunc() as i32 / CHUNK_HEIGHT;
        col.get(idx)
    }

}


pub struct ColPos {
    x: i32,
    y: i32,
}

impl ColPos {
    pub fn from_world_pos(pos: Vec3) -> Self {
        Self {x: (pos.x.trunc() as i32 / COL_SIZE), y: (pos.z.trunc() as i32 / COL_SIZE) }
    }

    pub fn idx(&self) -> u64 {
        spread(self.x as u64) + spread(self.y as u64) << 1
    }
}


pub struct Column {
    chunks: VecDeque<Chunk>,
    base: i32,
}

impl Column {
    pub fn get(&self, z: i32) -> Option<&Chunk> {
        let idx = z - self.base;
        self.chunks.get(idx as usize)
    }

    pub fn push_front(&mut self, chunk: Chunk) {
        self.chunks.push_front(chunk);
        self.base -= 1;
    }

    pub fn push_back(&mut self, chunk: Chunk) {
        self.chunks.push_back(chunk);
    }

}

pub struct Chunk {

}
