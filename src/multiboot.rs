//! Multiboot2 Information Structure parser for 27OS
//!
//! MATHEMATICAL INVARIANT: The Multiboot2 information structure is a sequence
//! of tagged records. We parse it by walking the tag list and extracting
//! only what we need: the framebuffer information.

/// Multiboot2 tag types we care about
const TAG_TYPE_END: u32 = 0;
const TAG_TYPE_FRAMEBUFFER: u32 = 8;

/// Represents the parsed Multiboot2 information structure.
pub struct Multiboot2Info {
    /// Base address of the Multiboot2 info structure in physical memory.
    base: usize,
    /// Total size of the structure in bytes.
    total_size: u32,
}

/// Parsed framebuffer information from a Multiboot2 tag.
#[derive(Debug, Clone, Copy)]
pub struct FramebufferInfo {
    pub addr: u64,
    pub pitch: u32,
    pub width: u32,
    pub height: u32,
    pub bpp: u8,
    pub fb_type: u8,
}

impl Multiboot2Info {
    /// Create a new Multiboot2Info from the raw pointer passed by the bootloader.
    ///
    /// # Safety
    /// The caller must guarantee that `ptr` points to a valid Multiboot2
    /// information structure in identity-mapped memory.
    pub unsafe fn new(ptr: usize) -> Self {
        let total_size = unsafe { *(ptr as *const u32) };
        Self {
            base: ptr,
            total_size,
        }
    }

    /// Walk the Multiboot2 tag list and find the framebuffer tag.
    ///
    /// Returns `Some(FramebufferInfo)` if a framebuffer tag is present,
    /// `None` otherwise.
    pub fn find_framebuffer(&self) -> Option<FramebufferInfo> {
        // Tags start at offset 8 from the base (after total_size and reserved fields)
        let mut offset = 8usize;

        while offset < self.total_size as usize {
            // Safety: We are reading within the bounds of the Multiboot2 structure
            // which is in identity-mapped memory provided by the bootloader.
            let tag_type = unsafe { *((self.base + offset) as *const u32) };
            let tag_size = unsafe { *((self.base + offset + 4) as *const u32) };

            if tag_type == TAG_TYPE_END {
                break;
            }

            if tag_type == TAG_TYPE_FRAMEBUFFER {
                // Framebuffer tag layout (after type and size):
                //   offset +  8: u64 framebuffer_addr
                //   offset + 16: u32 framebuffer_pitch
                //   offset + 20: u32 framebuffer_width
                //   offset + 24: u32 framebuffer_height
                //   offset + 28: u8  framebuffer_bpp
                //   offset + 29: u8  framebuffer_type
                let tag_base = self.base + offset;

                // Safety: Reading fields from a valid Multiboot2 framebuffer tag.
                let info = unsafe {
                    FramebufferInfo {
                        addr: *((tag_base + 8) as *const u64),
                        pitch: *((tag_base + 16) as *const u32),
                        width: *((tag_base + 20) as *const u32),
                        height: *((tag_base + 24) as *const u32),
                        bpp: *((tag_base + 28) as *const u8),
                        fb_type: *((tag_base + 29) as *const u8),
                    }
                };

                return Some(info);
            }

            // Tags are 8-byte aligned. Advance to the next tag.
            offset += ((tag_size as usize) + 7) & !7;
        }

        None
    }
}
