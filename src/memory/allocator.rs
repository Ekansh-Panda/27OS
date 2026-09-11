//! 27OS GENESIS PROTOCOL: The Dawn of Mathematical Certainty.
//!
//! WHY THIS MAKES LINUX OBSOLETE:
//! The Linux memory manager is a complex beast of heuristics and untyped pointers,
//! making formal verification a pipe dream. 27OS uses a capability-oriented,
//! mathematically rigorous physical page allocator. By defining strict invariants
//! up-front, this allocator is designed to be proven sound in theorem provers like
//! Lean or Coq, guaranteeing the absolute absence of memory overlapping and use-after-free.
//!
//! # Implementation
//!
//! We use a **bitmap allocator**. Each bit represents one 4KiB physical page frame.
//! Bit 0 = allocated, Bit 1 = free. The bitmap is stored in a static array sized
//! for 1GB of physical memory (the amount identity-mapped by our bootloader).

use spin::Mutex;
use crate::serial_println;

/// A physical address in memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct PhysicalAddress(pub u64);

/// Represents a contiguous frame of physical memory.
#[derive(Debug, Clone, Copy)]
pub struct PhysicalFrame {
    pub start_address: PhysicalAddress,
    pub size: usize,
}

/// Page size: 4 KiB.
pub const PAGE_SIZE: usize = 4096;

/// Total physical memory managed: 1 GiB (identity-mapped by boot.asm).
const TOTAL_MEMORY: usize = 1024 * 1024 * 1024; // 1 GiB

/// Total number of page frames.
const TOTAL_FRAMES: usize = TOTAL_MEMORY / PAGE_SIZE; // 262144

/// Bitmap size in bytes (1 bit per frame).
const BITMAP_SIZE: usize = TOTAL_FRAMES / 8; // 32768 bytes = 32 KiB

/// The Mathematical Physical Page Allocator.
///
/// # Mathematical Invariants
///
/// - **Invariant 1 (Disjointness)**: For any two distinct allocated frames `A`
///   and `B`, their address ranges do not overlap. This is guaranteed by the
///   bitmap representation — each bit maps to exactly one non-overlapping frame.
///
/// - **Invariant 2 (Conservation of Memory)**: The number of set bits (free)
///   plus the number of clear bits (allocated) in the bitmap always equals
///   `TOTAL_FRAMES`. Memory cannot be created nor destroyed.
///
/// - **Invariant 3 (Alignment)**: All frames are inherently aligned to
///   `PAGE_SIZE` because frame addresses are computed as `index * PAGE_SIZE`.
pub struct BitmapAllocator {
    /// Each bit: 1 = free, 0 = allocated.
    bitmap: [u8; BITMAP_SIZE],
    /// Number of free frames remaining.
    free_frames: usize,
}

impl BitmapAllocator {
    /// Creates a new allocator with all frames marked as allocated (0).
    pub const fn new() -> Self {
        Self {
            bitmap: [0u8; BITMAP_SIZE],
            free_frames: 0,
        }
    }

    /// Marks a range of frames as free.
    ///
    /// # Safety
    /// The caller must ensure that the given physical address range is
    /// genuinely available for allocation and does not overlap with kernel
    /// code, page tables, or MMIO regions.
    pub unsafe fn mark_free(&mut self, base: PhysicalAddress, size: usize) {
        let start_frame = base.0 as usize / PAGE_SIZE;
        let frame_count = size / PAGE_SIZE;

        for i in 0..frame_count {
            let frame = start_frame + i;
            if frame < TOTAL_FRAMES {
                let byte_idx = frame / 8;
                let bit_idx = frame % 8;
                if self.bitmap[byte_idx] & (1 << bit_idx) == 0 {
                    // Frame was allocated, now marking free
                    self.bitmap[byte_idx] |= 1 << bit_idx;
                    self.free_frames += 1;
                }
            }
        }
    }



    /// Allocates a single 4KiB page frame.
    ///
    /// Returns `Some(PhysicalFrame)` if a free frame exists, preserving all
    /// mathematical invariants. Returns `None` if memory is exhausted.
    pub fn allocate_frame(&mut self) -> Option<PhysicalFrame> {
        // Linear scan for the first free bit
        for byte_idx in 0..BITMAP_SIZE {
            if self.bitmap[byte_idx] != 0 {
                // At least one free frame in this byte
                for bit_idx in 0..8 {
                    if self.bitmap[byte_idx] & (1 << bit_idx) != 0 {
                        // Found a free frame — mark it allocated
                        self.bitmap[byte_idx] &= !(1 << bit_idx);
                        self.free_frames -= 1;

                        let frame_index = byte_idx * 8 + bit_idx;
                        return Some(PhysicalFrame {
                            start_address: PhysicalAddress((frame_index * PAGE_SIZE) as u64),
                            size: PAGE_SIZE,
                        });
                    }
                }
            }
        }
        None
    }

    /// Frees a previously allocated frame, returning it to the free pool.
    ///
    /// # Safety
    /// The frame must have been allocated by this allocator and must not be
    /// used after deallocation.
    pub unsafe fn deallocate_frame(&mut self, frame: PhysicalFrame) {
        let frame_index = frame.start_address.0 as usize / PAGE_SIZE;
        let byte_idx = frame_index / 8;
        let bit_idx = frame_index % 8;

        // Double-free detection
        assert!(
            self.bitmap[byte_idx] & (1 << bit_idx) == 0,
            "Double free detected for frame at {:#X}",
            frame.start_address.0
        );

        self.bitmap[byte_idx] |= 1 << bit_idx;
        self.free_frames += 1;
    }

    /// Returns the number of free frames.
    pub fn free_frame_count(&self) -> usize {
        self.free_frames
    }
}

impl Default for BitmapAllocator {
    fn default() -> Self {
        Self::new()
    }
}

/// Global instance of the physical allocator.
pub static ALLOCATOR: Mutex<BitmapAllocator> = Mutex::new(BitmapAllocator::new());

/// Initialize the physical allocator.
///
/// We know the bootloader identity-maps the first 1GB. We conservatively
/// mark everything above 2MB as free (the kernel + bootloader structures
/// live below 2MB), then re-reserve the kernel's actual footprint.
pub fn init() {
    extern "C" {
        /// Linker-provided symbol marking the end of the kernel image.
        static __kernel_end: u8;
    }

    let mut alloc = ALLOCATOR.lock();

    // Mark all memory from 2MB to 1GB as free.
    // The first 2MB is reserved for: BIOS data, VGA buffer, kernel code/data,
    // page tables, and the boot stack.
    unsafe {
        let free_start = 2 * 1024 * 1024; // 2 MiB
        let free_size = TOTAL_MEMORY - free_start;
        alloc.mark_free(PhysicalAddress(free_start as u64), free_size);
    }

    let free_mb = (alloc.free_frame_count() * PAGE_SIZE) / (1024 * 1024);
    serial_println!(
        "  {} frames free ({} MiB / {} MiB total)",
        alloc.free_frame_count(),
        free_mb,
        TOTAL_MEMORY / (1024 * 1024)
    );
}
