/* ============================================================================
 * vga.c - VGA Text Mode Driver Implementation for 27OS
 * ============================================================================
 * 
 * VGA TEXT MODE MEMORY LAYOUT
 * ===========================
 * VGA text mode uses a memory-mapped buffer at physical address 0xB8000.
 * The buffer contains 80x25 = 2000 character cells.
 * Each cell is 2 bytes:
 *   Byte 0: ASCII character code
 *   Byte 1: Attribute byte (color)
 * 
 * Total buffer size: 2000 cells × 2 bytes = 4000 bytes (0xB8000 to 0xB8FA0)
 * 
 * ATTRIBUTE BYTE FORMAT
 * =====================
 * Bit layout: [Blink][Background R][Background G][Background B][Intensity][Foreground R][Foreground G][Foreground B]
 * 
 * Simplified:
 *   Bits 0-3: Foreground color (16 colors)
 *   Bits 4-6: Background color (8 colors)
 *   Bit 7: Blink bit (usually unused, sometimes extends background color)
 * 
 * Example: 0x1F = 0001 1111 = Blue background, White foreground
 * 
 * VOLATILE KEYWORD
 * ================
 * We use 'volatile' for the video memory pointer because:
 *   1. The video hardware might modify the memory independently
 *   2. Prevents the compiler from caching/optimizing away writes
 *   3. Ensures each write operation actually happens in order
 */

#include "vga.h"

/* Global cursor position */
static int cursor_x = 0;  /* Current column (0-79) */
static int cursor_y = 0;  /* Current row (0-24) */

/* Current text color (default: light gray on black) */
static uint8_t current_color = COLOR_DEFAULT;

/* 
 * Pointer to VGA text buffer
 * 
 * This is a volatile pointer because the VGA hardware can access this memory
 * independently of the CPU. The volatile keyword tells the compiler:
 *   - Don't optimize away writes to this memory
 *   - Always read/write directly, never cache the value
 *   - Maintain the order of operations
 * 
 * We cast the VGA_MEMORY address to a pointer to uint16_t because each
 * VGA cell is 2 bytes (character + attribute).
 */
static volatile uint16_t *vga_buffer = (volatile uint16_t *)VGA_MEMORY;

/*
 * vga_entry - Create a VGA character entry
 * 
 * Combines an ASCII character and a color attribute into a single 16-bit value
 * suitable for writing to VGA memory.
 * 
 * Parameters:
 *   c - ASCII character
 *   color - Attribute byte (foreground and background color)
 * 
 * Returns: 16-bit VGA entry ([color byte][character byte])
 */
static inline uint16_t vga_entry(char c, uint8_t color) {
    /* Combine character (lower 8 bits) with color (upper 8 bits) */
    return (uint16_t)c | ((uint16_t)color << 8);
}

/*
 * vga_offset - Calculate buffer offset from (x, y) coordinates
 * 
 * VGA memory is linear, so we need to convert 2D coordinates to a 1D offset.
 * 
 * Parameters:
 *   x - Column (0-79)
 *   y - Row (0-24)
 * 
 * Returns: Buffer offset (0-1999)
 * 
 * Formula: offset = y * VGA_WIDTH + x
 * Example: Position (5, 2) → offset = 2 * 80 + 5 = 165
 */
static inline int vga_offset(int x, int y) {
    return y * VGA_WIDTH + x;
}

/*
 * vga_scroll - Scroll the screen up by one line
 * 
 * Copies each line to the line above it, effectively scrolling the content up.
 * The bottom line is filled with spaces.
 */
static void vga_scroll(void) {
    /* Copy each line to the line above it */
    for (int y = 0; y < VGA_HEIGHT - 1; y++) {
        for (int x = 0; x < VGA_WIDTH; x++) {
            int src_offset = vga_offset(x, y + 1);
            int dst_offset = vga_offset(x, y);
            vga_buffer[dst_offset] = vga_buffer[src_offset];
        }
    }
    
    /* Clear the last line */
    for (int x = 0; x < VGA_WIDTH; x++) {
        int offset = vga_offset(x, VGA_HEIGHT - 1);
        vga_buffer[offset] = vga_entry(' ', current_color);
    }
}

/*
 * vga_newline - Move cursor to the beginning of the next line
 * 
 * Moves the cursor to column 0 of the next row.
 * If already at the bottom row, scrolls the screen up.
 */
static void vga_newline(void) {
    cursor_x = 0;
    cursor_y++;
    
    /* If we've gone past the bottom, scroll up */
    if (cursor_y >= VGA_HEIGHT) {
        vga_scroll();
        cursor_y = VGA_HEIGHT - 1;
    }
}

/*
 * vga_init - Initialize the VGA driver
 * 
 * Clears the screen and resets the cursor position.
 * Should be called once during kernel initialization.
 */
void vga_init(void) {
    cursor_x = 0;
    cursor_y = 0;
    current_color = COLOR_DEFAULT;
    vga_clear();
}

/*
 * vga_clear - Clear the entire screen
 * 
 * Fills all 2000 character cells with spaces using the current color.
 * Resets the cursor to the top-left corner.
 */
void vga_clear(void) {
    /* Fill entire screen with spaces */
    for (int y = 0; y < VGA_HEIGHT; y++) {
        for (int x = 0; x < VGA_WIDTH; x++) {
            int offset = vga_offset(x, y);
            vga_buffer[offset] = vga_entry(' ', current_color);
        }
    }
    
    /* Reset cursor to top-left */
    cursor_x = 0;
    cursor_y = 0;
}

/*
 * vga_set_color - Change the current text color
 * 
 * All subsequent text output will use this color until changed again.
 */
void vga_set_color(uint8_t color) {
    current_color = color;
}

/*
 * kputchar - Print a single character at the current cursor position
 * 
 * Handles special characters:
 *   '\n' - Newline: moves to the beginning of the next line
 *   '\r' - Carriage return: moves to the beginning of the current line
 *   '\t' - Tab: moves forward by 4 spaces (aligned to multiple of 4)
 *   '\b' - Backspace: moves cursor back one position
 * 
 * For printable characters, writes to video memory and advances cursor.
 */
void kputchar(char c) {
    /* Handle special characters */
    if (c == '\n') {
        /* Newline: move to next line */
        vga_newline();
        return;
    } else if (c == '\r') {
        /* Carriage return: move to beginning of line */
        cursor_x = 0;
        return;
    } else if (c == '\t') {
        /* Tab: move to next multiple of 4 */
        cursor_x = (cursor_x + 4) & ~(4 - 1);
        if (cursor_x >= VGA_WIDTH) {
            vga_newline();
        }
        return;
    } else if (c == '\b') {
        /* Backspace: move cursor back */
        if (cursor_x > 0) {
            cursor_x--;
        } else if (cursor_y > 0) {
            cursor_y--;
            cursor_x = VGA_WIDTH - 1;
        }
        return;
    }
    
    /* Print the character at current cursor position */
    int offset = vga_offset(cursor_x, cursor_y);
    vga_buffer[offset] = vga_entry(c, current_color);
    
    /* Advance cursor */
    cursor_x++;
    
    /* Wrap to next line if needed */
    if (cursor_x >= VGA_WIDTH) {
        vga_newline();
    }
}

/*
 * kprint - Print a null-terminated string
 * 
 * Iterates through the string and prints each character using kputchar.
 * Supports all special characters handled by kputchar.
 */
void kprint(const char *str) {
    /* Safety check: null pointer */
    if (!str) {
        return;
    }
    
    /* Print each character until null terminator */
    while (*str) {
        kputchar(*str);
        str++;
    }
}

/*
 * kprint_color - Print a string with a specific color
 * 
 * Temporarily changes the current color, prints the string,
 * then restores the original color.
 */
void kprint_color(const char *str, uint8_t color) {
    /* Save the current color */
    uint8_t old_color = current_color;
    
    /* Set new color and print */
    current_color = color;
    kprint(str);
    
    /* Restore original color */
    current_color = old_color;
}