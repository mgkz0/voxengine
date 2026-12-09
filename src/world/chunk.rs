use std::collections::HashMap;

use crate::objects::block::Block;
use crate::objects::collision::Collider;
use crate::world::{CHUNK_HEIGHT, COL_AREA, COL_SIZE};

pub enum ColType {
    AABB,
    Sphere,
    Mesh,
    None,
}

impl ColType {
    pub fn from_collider(collider: Option<Collider>) -> Self {
        let Some(collider) = collider else {
            return Self::None;
        };
        match collider {
            Collider::AABB { .. } => Self::AABB,
            Collider::Sphere { .. } => Self::Sphere,
            Collider::Mesh => Self::Mesh,
            _ => Self::None,
        }
    }
}

pub struct BlockMeta {
    pub rot: [u16; 3],
    pub col: ColType,
}

impl BlockMeta {
    pub fn from_block(block: &Block) -> Self {
        let col = ColType::from_collider(block.collider);
        let rot = block.obj.rot.as_u16vec3().to_array();
        Self { rot, col }
    }
}

pub struct BlockPos {
    pub x: u16,
    pub y: u16,
    pub z: u16,
}

impl BlockPos {
    pub fn new(x: u16, y: u16, z: u16) -> Self {
        Self { x, y, z }
    }

    pub fn addr(&self) -> usize {
        (self.y * COL_AREA + self.z * COL_SIZE + self.x) as usize
    }

    pub fn from_addr(&self, idx: usize) -> Self {
        let idx = idx as u16;
        let y = idx / COL_AREA;
        let x = idx % COL_SIZE;
        let z = (idx / COL_SIZE) % COL_SIZE;
        Self::new(x, y, z)
    }
}

// Block encodings: 1 bit of blocks - if 1 that mean that block have meta, if 0 that mean they not.
// Other 15 bits just block_id. Block meta optional, by default blocks don't have a meta mappings.
const META_FLAG: u16 = 1 << 15;
const BLOCK_ID_MASK: u16 = !META_FLAG;

pub struct Chunk {
    blocks: Box<[u16; 65536]>,
    block_meta: HashMap<usize, BlockMeta>,
}

impl Chunk {
    pub fn empty() -> Self {
        Self {
            blocks: Box::new([0; 65536]),
            block_meta: HashMap::new(),
        }
    }
    pub fn block_id(&self, pos: &BlockPos) -> u16 {
        self.blocks[pos.addr()] & BLOCK_ID_MASK
    }

    pub fn has_meta(&self, pos: &BlockPos) -> bool {
        self.blocks[pos.addr()] & META_FLAG != 0
    }

    pub fn set_block(&mut self, pos: &BlockPos, block: &Block) {
        if !block.is_default() {
            let meta = BlockMeta::from_block(block);
            self.block_meta.insert(pos.addr(), meta);
            self.blocks[pos.addr()] = block.id | META_FLAG;
        } else {
            self.blocks[pos.addr()] = block.id & BLOCK_ID_MASK;
        }
    }
}
