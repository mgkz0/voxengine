use crate::objects::block::Block;
use crate::world::{CHUNK_HEIGHT, COL_AREA, COL_SIZE};

pub struct BlockPos {
    pub x: u16,
    pub y: u16,
    pub z: u16,
}

impl BlockPos {
    pub fn new(x: u16, y: u16, z: u16) -> Self {
        Self { x, y, z }
    }
}

pub struct Chunk {
    blocks: Box<[u16; 65536]>,
}

impl Chunk {
    pub fn empty() -> Self {
        Self {
            blocks: Box::new([0; 65536]),
        }
    }

    pub fn get_block_local_pos(&self, block_idx: u16) -> BlockPos {
        let y = block_idx / COL_AREA;
        let x = block_idx % COL_SIZE;
        let z = (block_idx / COL_SIZE) % COL_SIZE;
        BlockPos::new(x, y, z)
    }
}
