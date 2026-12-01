use mem::align::aligned_up;
use sdt::fdt::FDT;

pub struct PciAllocator {
    non_pref_next: usize, // next free address
    non_pref_end: usize,  // end of the region
    pref_next: usize,
    pref_end: usize,
}

impl PciAllocator {
    pub fn new(map: FDT) -> Self {
        Self {
            non_pref_next: map.pci_mmio_non_pref.base_address,
            non_pref_end: map.pci_mmio_non_pref.base_address + map.pci_mmio_non_pref.size,
            pref_next: map.pci_mmio_pref.base_address,
            pref_end: map.pci_mmio_pref.base_address + map.pci_mmio_pref.size,
        }
    }

    pub fn alloc_non_pref(&mut self, size: usize) -> Option<usize> {
        // BARs must be aligned to their own size
        // e.g. a 4KB BAR must be at a 4KB-aligned address
        let addr = aligned_up(self.non_pref_next, size);
        if addr + size > self.non_pref_end {
            return None; // out of space
        }
        self.non_pref_next = addr + size;
        Some(addr)
    }

    pub fn alloc_pref(&mut self, size: usize) -> Option<usize> {
        let addr = aligned_up(self.pref_next, size);
        if addr + size > self.pref_end {
            return None;
        }
        self.pref_next = addr + size;
        Some(addr)
    }
}
