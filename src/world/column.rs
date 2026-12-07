use std::collections::VecDeque;

use glam::Vec3;

use crate::world::{CHUNK_HEIGHT, COL_SIZE, chunk::Chunk};

fn spread(v: i32) -> u64 {
    let mut v = v as u64;
    v = (v | (v << 16)) & 0x0000_FFFF_0000_FFFF;
    v = (v | (v << 8)) & 0x00FF_00FF_00FF_00FF;
    v = (v | (v << 4)) & 0x0F0F_0F0F_0F0F_0F0F;
    v = (v | (v << 2)) & 0x3333_3333_3333_3333;
    v = (v | (v << 1)) & 0x5555_5555_5555_5555;
    v
}

pub struct ColPos {
    x: i32,
    y: i32,
}

impl ColPos {
    pub fn from_world_pos(pos: Vec3) -> Self {
        Self {
            x: (pos.x.trunc() as i32 / COL_SIZE as i32),
            y: (pos.z.trunc() as i32 / COL_SIZE as i32),
        }
    }

    pub fn idx(&self) -> u64 {
        spread(self.x) + spread(self.y) << 1
    }
}

pub struct Column {
    chunks: VecDeque<Chunk>,
    base: i32,
}

impl Column {
    pub fn get(&self, world_pos: Vec3) -> Option<&Chunk> {
        let ch_pos = world_pos.y.trunc() as i32 / CHUNK_HEIGHT as i32;
        self.chunks.get((ch_pos - self.base) as usize)
    }

    pub fn push_front(&mut self, chunk: Chunk) {
        self.chunks.push_front(chunk);
        self.base -= 1;
    }

    pub fn push_back(&mut self, chunk: Chunk) {
        self.chunks.push_back(chunk);
    }
}
