use std::collections::HashMap;

use glam::Vec3;

use crate::objects::block::Block;
use crate::objects::collision::Collider;
use crate::world::{CHUNK_HEIGHT, COL_AREA, COL_SIZE};

fn spread(v: i32) -> u64 {
    let mut v = v as u64;
    v = (v | (v << 16)) & 0x0000_FFFF_0000_FFFF;
    v = (v | (v << 8)) & 0x00FF_00FF_00FF_00FF;
    v = (v | (v << 4)) & 0x0F0F_0F0F_0F0F_0F0F;
    v = (v | (v << 2)) & 0x3333_3333_3333_3333;
    v = (v | (v << 1)) & 0x5555_5555_5555_5555;
    v
}

pub struct ChunkPos {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl ChunkPos {
    pub fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }
    pub fn from_world_pos(pos: &Vec3) -> Self {
        let x = pos.x.floor() as i32 / COL_SIZE as i32;
        let z = pos.z.floor() as i32 / COL_SIZE as i32;
        let y = pos.y.floor() as i32 / CHUNK_HEIGHT as i32;
        Self::new(x, y, z)
    }

    pub fn col_addr(&self) -> u64 {
        spread(self.x) + spread(self.y) << 1
    }
}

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
    // TODO ADD Block durability field to Block & BlockMeta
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

    pub fn from_world_pos(pos: &Vec3) -> Self {
        let chunk_pos = ChunkPos::from_world_pos(pos);
        let pos = pos.floor().as_ivec3();
        let x = (pos.x - (chunk_pos.x * COL_SIZE as i32)) as u16;
        let z = (pos.z - (chunk_pos.z * COL_SIZE as i32)) as u16;
        let y = (pos.y - (chunk_pos.y * CHUNK_HEIGHT as i32)) as u16;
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

    pub fn set(&mut self, pos: &BlockPos, block: &Block) {
        if !block.is_default() {
            let meta = BlockMeta::from_block(block);
            self.block_meta.insert(pos.addr(), meta);
            self.blocks[pos.addr()] = block.id | META_FLAG;
        } else {
            self.blocks[pos.addr()] = block.id & BLOCK_ID_MASK;
        }
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;

    use crate::world::chunk::{BlockPos, ChunkPos};
    // (world_pos, chunk_pos, block_loc_pos)
    fn get_test_poses() -> [(Vec3, ChunkPos, BlockPos); 4] {
        [
            (
                Vec3::new(15.0, 6.0, 46.0),
                ChunkPos::new(0, 0, 1),
                BlockPos::new(15, 6, 14),
            ),
            (
                Vec3::new(-76.0, 100.0, 0.0),
                ChunkPos::new(-3, 1, 0),
                BlockPos::new(20, 36, 0),
            ),
            (
                Vec3::new(-33.0, 10.0, -67.0),
                ChunkPos::new(-2, 0, -3),
                BlockPos::new(31, 10, 29),
            ),
            (
                Vec3::new(0.0, 0.0, 0.0),
                ChunkPos::new(0, 0, 0),
                BlockPos::new(0, 0, 0),
            ),
        ]
    }

    #[test]
    fn test_world_to_chunk_and_block_pos() {
        let poses = get_test_poses();
        for (w_pos, c_test, b_test) in &poses {
            let c_pos = ChunkPos::from_world_pos(w_pos);
            let b_pos = BlockPos::from_world_pos(w_pos);
            assert!(c_pos.x == c_test.x && c_pos.y == c_test.y && c_pos.z == c_test.z);
            assert!(b_pos.x == b_test.x && b_pos.y == b_test.y && b_pos.z == b_test.z);
        }
    }
}
