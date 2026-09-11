//! 27OS GENESIS PROTOCOL: The Nervous System.
//!
//! WHY THIS MAKES LINUX OBSOLETE:
//! Linux's interrupt handling is a sprawling monolithic beast scattered across
//! hundreds of C files. In 27OS, the Nervous System (IDT) is built with strict,
//! safe Rust abstractions. Exceptions are precisely typed, and the Timer Interrupt
//! directly feeds our Intent-Aware Scheduler, ensuring completely predictable
//! control flow with mathematical certainty.

use x86_64::structures::idt::{InterruptDescriptorTable, InterruptStackFrame, PageFaultErrorCode};
use pic8259::ChainedPics;
use spin::{Lazy, Mutex};
use crate::serial_println;
use crate::gdt;

// ---------------------------------------------------------------------------
// PIC Configuration
// ---------------------------------------------------------------------------

/// PIC1 is remapped to interrupt vectors 32–39.
pub const PIC_1_OFFSET: u8 = 32;
/// PIC2 is remapped to interrupt vectors 40–47.
pub const PIC_2_OFFSET: u8 = PIC_1_OFFSET + 8;

/// The chained 8259 PIC pair, safely wrapped in a Mutex.
pub static PICS: Mutex<ChainedPics> =
    Mutex::new(unsafe { ChainedPics::new(PIC_1_OFFSET, PIC_2_OFFSET) });

/// Hardware interrupt indices (offset from PIC_1_OFFSET).
#[derive(Debug, Clone, Copy)]
#[repr(u8)]
pub enum InterruptIndex {
    Timer = PIC_1_OFFSET,
    Keyboard = PIC_1_OFFSET + 1,
}

impl InterruptIndex {
    fn as_u8(self) -> u8 {
        self as u8
    }

}

// ---------------------------------------------------------------------------
// IDT
// ---------------------------------------------------------------------------

static IDT: Lazy<InterruptDescriptorTable> = Lazy::new(|| {
    let mut idt = InterruptDescriptorTable::new();

    // CPU exceptions
    idt.breakpoint.set_handler_fn(breakpoint_handler);
    idt.page_fault.set_handler_fn(page_fault_handler);

    // Safety: The double fault IST index is valid — the GDT/TSS has been
    // configured with a dedicated stack for it.
    unsafe {
        idt.double_fault
            .set_handler_fn(double_fault_handler)
            .set_stack_index(gdt::DOUBLE_FAULT_IST_INDEX);
    }

    // Hardware interrupts
    idt[InterruptIndex::Timer.as_u8()].set_handler_fn(timer_interrupt_handler);
    idt[InterruptIndex::Keyboard.as_u8()].set_handler_fn(keyboard_interrupt_handler);

    idt
});

/// Load the IDT. Must be called before enabling interrupts.
pub fn init() {
    IDT.load();
}

/// Initialize the 8259 PIC chips. Must be called after `init()` and before
/// `sti`. This remaps IRQ 0–15 to interrupt vectors 32–47 so they don't
/// collide with CPU exception vectors 0–31.
pub fn init_pic() {
    unsafe {
        PICS.lock().initialize();
    }
}

// ---------------------------------------------------------------------------
// Exception Handlers
// ---------------------------------------------------------------------------

extern "x86-interrupt" fn breakpoint_handler(stack_frame: InterruptStackFrame) {
    serial_println!("EXCEPTION: BREAKPOINT\n{:#?}", stack_frame);
}

extern "x86-interrupt" fn page_fault_handler(
    stack_frame: InterruptStackFrame,
    error_code: PageFaultErrorCode,
) {
    use x86_64::registers::control::Cr2;
    serial_println!("EXCEPTION: PAGE FAULT");
    serial_println!("Accessed Address: {:?}", Cr2::read());
    serial_println!("Error Code: {:?}", error_code);
    serial_println!("{:#?}", stack_frame);
    loop {
        x86_64::instructions::hlt();
    }
}

extern "x86-interrupt" fn double_fault_handler(
    stack_frame: InterruptStackFrame,
    _error_code: u64,
) -> ! {
    panic!("EXCEPTION: DOUBLE FAULT\n{:#?}", stack_frame);
}

// ---------------------------------------------------------------------------
// Hardware Interrupt Handlers
// ---------------------------------------------------------------------------

extern "x86-interrupt" fn timer_interrupt_handler(_stack_frame: InterruptStackFrame) {
    // Trigger the intent-aware scheduler tick
    crate::scheduler::schedule();

    // Acknowledge the interrupt — without this, the PIC blocks all further IRQs.
    // Safety: We are acknowledging the correct interrupt vector.
    unsafe {
        PICS.lock()
            .notify_end_of_interrupt(InterruptIndex::Timer.as_u8());
    }
}

extern "x86-interrupt" fn keyboard_interrupt_handler(_stack_frame: InterruptStackFrame) {
    use x86_64::instructions::port::Port;

    // Read the scancode from the PS/2 data port (0x60).
    let mut port = Port::new(0x60);
    let scancode: u8 = unsafe { port.read() };

    // Push into the keyboard event queue for user-space polling.
    crate::drivers::keyboard::handle_scancode(scancode);

    // Acknowledge the interrupt.
    unsafe {
        PICS.lock()
            .notify_end_of_interrupt(InterruptIndex::Keyboard.as_u8());
    }
}
