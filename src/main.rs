//! 27OS GENESIS PROTOCOL: The Dawn of Mathematical Certainty.
//!
//! WHY THIS MAKES LINUX OBSOLETE:
//! Linux is a monolithic labyrinth of C code, riddled with memory safety vulnerabilities
//! and global state that makes formal verification impossible. 27OS utilizes a memory-safe
//! microkernel architecture in Rust, replacing global syscalls with strictly typed,
//! capability-based message passing. We trade historical baggage for mathematical infallibility.

#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]

pub mod ipc;
pub mod memory;
pub mod gdt;
pub mod interrupts;
pub mod scheduler;
pub mod drivers;
pub mod fs;
pub mod userland;
pub mod multiboot;
pub mod graphics;
// Phase 5 modules — Ring 3 transition requires user-accessible page mappings.
// These are architecturally complete but deferred until paging supports user pages.
pub mod usermode;
pub mod syscall;

use core::panic::PanicInfo;
use uart_16550::SerialPort;
use spin::Mutex;

// ---------------------------------------------------------------------------
// Serial I/O — the kernel's primary debug output channel
// ---------------------------------------------------------------------------

static SERIAL1: Mutex<SerialPort> = Mutex::new(unsafe { SerialPort::new(0x3F8) });

#[macro_export]
macro_rules! serial_print {
    ($($arg:tt)*) => ($crate::_print(format_args!($($arg)*)));
}

#[macro_export]
macro_rules! serial_println {
    () => ($crate::serial_print!("\n"));
    ($fmt:expr) => ($crate::serial_print!(concat!($fmt, "\n")));
    ($fmt:expr, $($arg:tt)*) => ($crate::serial_print!(
        concat!($fmt, "\n"), $($arg)*));
}

#[doc(hidden)]
pub fn _print(args: core::fmt::Arguments) {
    use core::fmt::Write;
    // Disable interrupts while holding the serial lock to prevent deadlocks
    // if an interrupt handler also tries to print.
    x86_64::instructions::interrupts::without_interrupts(|| {
        let mut serial = SERIAL1.lock();
        serial.write_fmt(args).expect("Printing to serial failed");
    });
}

// ---------------------------------------------------------------------------
// Kernel Entry Point — called by boot.asm after entering 64-bit long mode
// ---------------------------------------------------------------------------

/// The Rust kernel entry point.
///
/// Called by `boot.asm` → `long_mode_start` → `call rust_main`.
/// At this point the CPU is in 64-bit long mode with identity-mapped paging
/// (first 1GB), interrupts disabled, and RDI holding the Multiboot2 info pointer.
#[no_mangle]
pub extern "C" fn rust_main(multiboot_info_ptr: usize) -> ! {
    // 1. Serial — must be first so all subsequent stages can log
    SERIAL1.lock().init();
    serial_println!("============================================");
    serial_println!("  27OS Genesis Protocol Initiated");
    serial_println!("  Capability-based microkernel booting...");
    serial_println!("============================================");

    // Parse Multiboot2 info structure
    let multiboot_info = unsafe { multiboot::Multiboot2Info::new(multiboot_info_ptr) };
    
    // Initialize Graphics Compositor
    graphics::init(&multiboot_info);

    // 2. GDT + TSS (provides the double-fault IST stack)
    gdt::init();
    serial_println!("[BOOT] GDT & TSS loaded.");

    // 3. IDT (CPU exception handlers + hardware interrupt handlers)
    interrupts::init();
    serial_println!("[BOOT] IDT loaded.");

    // 4. PIC — remap hardware interrupts and unmask timer + keyboard
    interrupts::init_pic();
    serial_println!("[BOOT] PIC initialized (IRQs remapped to 32-47).");

    // 5. Physical memory allocator
    memory::allocator::init();
    serial_println!("[BOOT] Physical page allocator online.");

    // 6. Drivers
    serial_println!("[BOOT] Keyboard driver ready (IRQ 1).");

    // 7. Spurious Shell
    userland::shell::init();

    // 7.5 Semantic Concept Graph
    fs::scg::init();

    // 8. Enable interrupts — the kernel is now conscious
    x86_64::instructions::interrupts::enable();
    serial_println!("[BOOT] Interrupts ENABLED. System is conscious.");

    serial_println!("============================================");
    serial_println!("  27OS Master Initialization Complete.");
    serial_println!("  Type on the keyboard to interact.");
    serial_println!("============================================");

    // Halt loop — the CPU sleeps until the next interrupt (timer/keyboard),
    // which wakes it to run the appropriate handler, then halts again.
    loop {
        if let Some(ch) = drivers::keyboard::KEY_QUEUE.lock().pop() {
            userland::shell::process_keypress(ch);
        } else {
            x86_64::instructions::hlt();
        }
    }
}

// ---------------------------------------------------------------------------
// Panic Handler
// ---------------------------------------------------------------------------

/// Custom panic handler that halts the CPU safely and prints the panic location.
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    // Disable interrupts so we don't re-enter
    x86_64::instructions::interrupts::disable();

    serial_println!("========== KERNEL PANIC ==========");
    if let Some(location) = info.location() {
        serial_println!("Location: {}:{}", location.file(), location.line());
    }
    serial_println!("Message: {}", info.message());
    serial_println!("==================================");

    loop {
        x86_64::instructions::hlt();
    }
}
