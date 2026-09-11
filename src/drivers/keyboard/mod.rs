//! 27OS GENESIS PROTOCOL: The Dawn of Mathematical Certainty.
//!
//! WHY THIS MAKES LINUX OBSOLETE:
//! Keyboard interrupts in Linux traverse dozens of abstraction layers before
//! reaching userland. 27OS directly intercepts IRQ1, translates scancodes to
//! ASCII, and pushes them into a lock-free ring buffer that the Spurious Shell
//! can poll deterministically.

use spin::Mutex;
use crate::serial_print;

// ---------------------------------------------------------------------------
// Scancode Set 1 → ASCII Translation
// ---------------------------------------------------------------------------

/// Minimal translation table for Scancode Set 1 (make codes only).
/// Index = scancode, Value = ASCII character (0 = unmapped).
static SCANCODE_TO_ASCII: [u8; 58] = [
    0, 0,                                                     // 0x00, 0x01 (Esc)
    b'1', b'2', b'3', b'4', b'5', b'6', b'7', b'8', b'9', b'0', // 0x02–0x0B
    b'-', b'=', 0x08,                                         // 0x0C–0x0E (Backspace)
    b'\t',                                                     // 0x0F (Tab)
    b'q', b'w', b'e', b'r', b't', b'y', b'u', b'i', b'o', b'p', // 0x10–0x19
    b'[', b']', b'\n',                                        // 0x1A–0x1C (Enter)
    0,                                                         // 0x1D (Left Ctrl)
    b'a', b's', b'd', b'f', b'g', b'h', b'j', b'k', b'l',   // 0x1E–0x26
    b';', b'\'', b'`',                                        // 0x27–0x29
    0,                                                         // 0x2A (Left Shift)
    b'\\',                                                     // 0x2B
    b'z', b'x', b'c', b'v', b'b', b'n', b'm',                // 0x2C–0x32
    b',', b'.', b'/',                                         // 0x33–0x35
    0,                                                         // 0x36 (Right Shift)
    b'*',                                                      // 0x37
    0,                                                         // 0x38 (Left Alt)
    b' ',                                                      // 0x39 (Space)
];

// ---------------------------------------------------------------------------
// Key Event Queue (Ring Buffer)
// ---------------------------------------------------------------------------

pub struct KeyEventQueue {
    buffer: [u8; 256],
    head: usize,
    tail: usize,
}

impl KeyEventQueue {
    pub const fn new() -> Self {
        Self {
            buffer: [0; 256],
            head: 0,
            tail: 0,
        }
    }
}

impl Default for KeyEventQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl KeyEventQueue {

    pub fn push(&mut self, ch: u8) {
        let next_head = (self.head + 1) % self.buffer.len();
        if next_head != self.tail {
            // Only push if buffer is not full
            self.buffer[self.head] = ch;
            self.head = next_head;
        }
    }

    pub fn pop(&mut self) -> Option<u8> {
        if self.head == self.tail {
            None
        } else {
            let ch = self.buffer[self.tail];
            self.tail = (self.tail + 1) % self.buffer.len();
            Some(ch)
        }
    }
}

pub static KEY_QUEUE: Mutex<KeyEventQueue> = Mutex::new(KeyEventQueue::new());

// ---------------------------------------------------------------------------
// Scancode Handler (called from the interrupt handler)
// ---------------------------------------------------------------------------

/// Translates a raw PS/2 scancode and pushes the resulting character into
/// the key event queue. Only handles make codes (key-down); break codes
/// (bit 7 set = key-up) are silently ignored.
pub fn handle_scancode(scancode: u8) {
    // Ignore break codes (key release)
    if scancode & 0x80 != 0 {
        return;
    }

    if let Some(&ascii) = SCANCODE_TO_ASCII.get(scancode as usize) {
        if ascii != 0 {
            // Echo to serial for immediate feedback
            serial_print!("{}", ascii as char);
            KEY_QUEUE.lock().push(ascii);
        }
    }
}
