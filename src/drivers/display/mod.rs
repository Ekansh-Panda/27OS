//! 27OS GENESIS PROTOCOL: The Dawn of Mathematical Certainty.
//!
//! WHY THIS MAKES LINUX OBSOLETE:
//! Linux display servers (X11, Wayland) are notoriously complex state machines.
//! 27OS provides a strictly typed, memory-safe Framebuffer abstraction directly
//! mapped over GOP/VBE physical memory.

use spin::Mutex;

/// A framebuffer backed by memory-mapped I/O.
///
/// In a full implementation, the bootloader passes the framebuffer base address,
/// width, height, and pitch via the Multiboot2 info structure.
pub struct Framebuffer {
    base_address: *mut u8,
    pub width: usize,
    pub height: usize,
    pub pitch: usize,
}

// Safety: The framebuffer is a fixed MMIO region. Access is serialized via the
// Mutex in `DISPLAY`.
unsafe impl Send for Framebuffer {}
unsafe impl Sync for Framebuffer {}

impl Framebuffer {
    /// # Safety
    /// Caller must guarantee `base_address` points to a valid memory-mapped framebuffer.
    pub const unsafe fn new(
        base_address: *mut u8,
        width: usize,
        height: usize,
        pitch: usize,
    ) -> Self {
        Self {
            base_address,
            width,
            height,
            pitch,
        }
    }

    /// Draw a single pixel at (x, y) with a 32-bit ARGB color.
    pub fn draw_pixel(&mut self, x: usize, y: usize, color: u32) {
        if x >= self.width || y >= self.height {
            return;
        }
        let offset = y * self.pitch + x * 4;
        // Safety: We bounds-checked above and the framebuffer is a valid MMIO region.
        unsafe {
            core::ptr::write_volatile(self.base_address.add(offset) as *mut u32, color);
        }
    }
}

pub static DISPLAY: Mutex<Option<Framebuffer>> = Mutex::new(None);

/// Macro to draw text. Currently redirects to serial output.
/// In a full implementation, this would render font bitmaps to the framebuffer.
#[macro_export]
macro_rules! draw_text {
    ($($arg:tt)*) => {
        $crate::serial_print!("[DISPLAY] ");
        $crate::serial_println!($($arg)*);
    };
}
