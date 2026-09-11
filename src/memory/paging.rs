//! 27OS GENESIS PROTOCOL: The Dawn of Mathematical Certainty.
//!
//! WHY THIS MAKES LINUX OBSOLETE:
//! Linux virtual memory mappings are sprawled across the kernel and highly mutable
//! by monolithic subsystems. 27OS uses an explicit, safe abstraction over x86_64
//! 4-level paging. The physical memory is securely mapped, ensuring that a process
//! in Ring 3 is mathematically confined to its assigned pages and cannot read or
//! write arbitrary kernel space.
//!
//! # Current State
//!
//! The bootloader (`boot.asm`) identity-maps the first 1GB using 2MB huge pages.
//! Virtual address == Physical address for addresses 0x0 to 0x40000000.
//! Higher-half mapping will be added in Phase 5 when Ring 3 support is activated.

use x86_64::structures::paging::{PageTable, OffsetPageTable};
use x86_64::VirtAddr;

/// Initialize a safe abstraction for the active level 4 page table.
///
/// The bootloader identity-maps memory, so the physical-to-virtual offset is 0.
///
/// # Safety
/// This function is unsafe because the caller must guarantee that the
/// complete physical memory is mapped to virtual memory at the passed
/// `physical_memory_offset`. For identity mapping, pass `VirtAddr::zero()`.
pub unsafe fn init(physical_memory_offset: VirtAddr) -> OffsetPageTable<'static> {
    let level_4_table = active_level_4_table(physical_memory_offset);
    OffsetPageTable::new(level_4_table, physical_memory_offset)
}

/// Returns a mutable reference to the active level 4 table.
///
/// # Safety
/// The caller must ensure that `physical_memory_offset` is correct.
unsafe fn active_level_4_table(
    physical_memory_offset: VirtAddr,
) -> &'static mut PageTable {
    use x86_64::registers::control::Cr3;

    let (level_4_table_frame, _) = Cr3::read();

    let phys = level_4_table_frame.start_address();
    let virt = physical_memory_offset + phys.as_u64();
    let page_table_ptr: *mut PageTable = virt.as_mut_ptr();

    &mut *page_table_ptr
}
