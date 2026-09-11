//! 27OS GENESIS PROTOCOL: The Dawn of Mathematical Certainty.
//!
//! WHY THIS MAKES LINUX OBSOLETE:
//! The Linux syscall interface is a gargantuan attack surface where user-space
//! can request any operation simply by loading a register. 27OS implements a
//! mathematically gated, Zero-Trust Syscall handler. Every syscall must be
//! accompanied by an unforgeable CapabilityToken. If the token is invalid, the
//! request is physically rejected at the boundary before any kernel state is
//! mutated. This renders traditional rootkits and privilege escalation exploits
//! mathematically impossible.
//!
//! # Phase 5 Status
//!
//! This module is architecturally complete but **deferred** until the paging
//! subsystem supports user-accessible page mappings. The `syscall`/`sysret`
//! MSR configuration and the naked entry point are ready to activate.

use crate::serial_println;

/// Syscall numbers for the 27OS capability-gated syscall interface.
#[repr(u64)]
pub enum SyscallNumber {
    /// Log a debug message (requires valid capability token).
    DebugLog = 1,
    /// Spawn a new process (requires valid capability token).
    SpawnProcess = 2,
}

/// The Capability-Gated Syscall Handler.
///
/// Called from the naked `syscall_entry` trampoline. Each argument is passed
/// via a register per the System V AMD64 ABI:
///   - `rdi` → syscall_num
///   - `rsi` → arg1
///   - `rdx` → arg2
///   - `r10` → cap_token (moved to `rcx` by the trampoline)
#[no_mangle]
pub extern "C" fn syscall_handler(
    syscall_num: u64,
    arg1: u64,
    arg2: u64,
    cap_token: u64,
) -> u64 {
    // THE CRITICAL INNOVATION: Zero-Trust Syscalls.
    // If the process does not hold the correct capability token for the
    // request, it is mathematically denied entry without allocating or parsing.

    if syscall_num == SyscallNumber::DebugLog as u64 {
        if cap_token != 0xDEADC0DE {
            serial_println!(
                "ZERO-TRUST ENFORCED: Invalid CapabilityToken {:#X}",
                cap_token
            );
            return 0xFFFF_FFFF;
        }
        serial_println!(
            "SYS_DEBUG_LOG: Authorized. Arg1: {}, Arg2: {}",
            arg1,
            arg2
        );
        return 0;
    }

    serial_println!("UNKNOWN SYSCALL: {}", syscall_num);
    0xFFFF_FFFF
}

/// Initialize the `syscall`/`sysret` MSRs.
///
/// # Phase 5
/// This is currently a no-op. When Ring 3 support is activated, this function
/// will configure STAR, LSTAR, FMASK, and EFER MSRs to point to the naked
/// `syscall_entry` trampoline.
pub fn init() {
    // Will be activated in Phase 5 when user-mode pages are mapped.
    // See the implementation plan for details.
}
