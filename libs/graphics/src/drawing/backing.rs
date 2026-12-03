use alloc::{collections::VecDeque, vec::Vec};

use crate::drawing::texture::Texture2D;

pub struct TextureBacking {
    buffer: Vec<u8>,
}
impl TextureBacking {
    pub fn destroy(&mut self) {}
}

struct TextureHandle {
    id: u32,
    generation: u32,
}
impl TextureHandle {
    pub fn is_valid(&self) -> bool {
        self.id != 0
    }
    pub fn empty() -> Self {
        Self {
            id: 0,
            generation: 0,
        }
    }
}

pub struct TextureEntry {
    texture: Texture2D,
    backing: TextureBacking,
}

struct Slot<T> {
    value: Option<T>,
    generation: u32,
}

struct TextureRegistry {
    slots: Vec<Slot<TextureEntry>>,
    free: Vec<usize>,
}

impl TextureRegistry {
    pub fn slot_mut(&mut self, id: usize) -> Option<&mut Slot<TextureEntry>> {
        self.slots.get_mut(id)
    }
    pub fn slot(&self, id: usize) -> Option<&Slot<TextureEntry>> {
        self.slots.get(id)
    }
    pub fn register(&mut self, slot: TextureEntry) -> Result<(), ()> {
        let Some(index) = self.take_free_index() else {
            return Err(());
        };
        self.slots[index].value = Some(slot);
        Ok(())
    }
    pub fn deregister(&mut self, id: usize) -> Option<TextureEntry> {
        self.slots.get_mut(id)?.value.take()
    }
    pub fn take_free_index(&mut self) -> Option<usize> {
        self.free
            .pop()
            .or(self.slots.iter().position(|s| s.value.is_none()))
    }
    pub fn destroy_all(&mut self) {
        for slot in self.slots.iter_mut() {
            if let Some(entry) = &mut slot.value {
                entry.backing.destroy();
            }
            slot.value = None;
        }
    }
}
