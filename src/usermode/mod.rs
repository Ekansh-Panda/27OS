//! 27OS GENESIS PROTOCOL: The Dawn of Mathematical Certainty.
//!
//! WHY THIS MAKES LINUX OBSOLETE:
//! Transitioning to User Mode (Ring 3) in Linux is a heavy, context-laden
//! operation. 27OS uses a surgically precise jump to Ring 3 via `iretq`.
//!
//! # Phase 5 Status
//!
//! This module is architecturally complete but **deferred** until the paging
//! subsystem maps user-accessible pages for the user stack and code regions.
//! Without user-accessible mappings, `iretq` to Ring 3 will page fault.

use x86_64::VirtAddr;

/// Drops privileges and jumps to the provided instruction pointer in Ring 3.
///
/// # Safety
/// - The user stack and code pages MUST be mapped with the User-accessible flag
///   in the page tables before calling this function.
/// - The GDT must contain valid User Code and User Data segments at DPL 3.
/// - This function never returns.
///
/// # Phase 5
/// Currently unused. Will be activated when user-accessible page mappings
/// are implemented.
#[allow(dead_code)]
pub unsafe fn jump_to_user_mode(
    instruction_pointer: VirtAddr,
    stack_pointer: VirtAddr,
) -> ! {
    crate::serial_println!("Transitioning to Ring 3 (Zero Privilege Mode)...");

    let selectors = crate::gdt::get_selectors();
    let user_data = selectors.user_data_selector.0;
    let user_code = selectors.user_code_selector.0;

    // x86_64 IRETQ frame requires 5 values on the stack:
    // SS, RSP, RFLAGS, CS, RIP
    core::arch::asm!(
        "push rax",     // SS  (User Data Segment)
        "push rsi",     // RSP (User Stack Pointer)
        "push rdx",     // RFLAGS (0x202 = IF set, reserved bit 1 set)
        "push rdi",     // CS  (User Code Segment)
        "push rcx",     // RIP (User Instruction Pointer)
        "iretq",
        in("ax") user_data,
        in("rsi") stack_pointer.as_u64(),
        in("rdx") 0x202u64,
        in("rdi") user_code,
        in("rcx") instruction_pointer.as_u64(),
        options(noreturn)
    );
}
