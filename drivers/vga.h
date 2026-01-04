/* ============================================================================
 * vga.h - VGA Text Mode Driver Header for 27OS
 * ============================================================================
 * This header defines the interface for the VGA text mode driver.
 * VGA text mode provides an 80x25 character display at memory address 0xB8000.
 */

#ifndef VGA_H
#define VGA_H

#include <stdint.h>

/* VGA Display Configuration */
#define VGA_WIDTH  80    /* Number of columns (characters per row) */
#define VGA_HEIGHT 25    /* Number of rows (lines) */
#define VGA_MEMORY 0xB8000  /* Physical address of VGA text buffer */

/*
 * VGA Color Palette (16 colors)
 * =============================
 * VGA text mode supports 16 foreground colors and 8 background colors.
 * Each color is represented by a 4-bit value (0-15).
 * 
 * Color byte format: [Background (4 bits)][Foreground (4 bits)]
 * Example: 0x1F = blue background (1), white foreground (15)
 */

/* Standard VGA Colors */
#define COLOR_BLACK        0   /* Pure black */
#define COLOR_BLUE         1   /* Dark blue */
#define COLOR_GREEN        2   /* Dark green */
#define COLOR_CYAN         3   /* Dark cyan */
#define COLOR_RED          4   /* Dark red */
#define COLOR_MAGENTA      5   /* Dark magenta */
#define COLOR_BROWN        6   /* Brown/dark yellow */
#define COLOR_LIGHT_GRAY   7   /* Light gray (default text color) */
#define COLOR_DARK_GRAY    8   /* Dark gray */
#define COLOR_LIGHT_BLUE   9   /* Light blue */
#define COLOR_LIGHT_GREEN  10  /* Light green */
#define COLOR_LIGHT_CYAN   11  /* Light cyan */
#define COLOR_LIGHT_RED    12  /* Light red */
#define COLOR_LIGHT_MAGENTA 13 /* Light magenta */
#define COLOR_YELLOW       14  /* Yellow (light brown) */
#define COLOR_WHITE        15  /* Pure white */

/* Default color scheme: Light gray text on black background */
#define COLOR_DEFAULT ((COLOR_BLACK << 4) | COLOR_LIGHT_GRAY)

/*
 * VGA Driver Functions
 * ====================
 */

/*
 * vga_init - Initialize the VGA text mode driver
 * 
 * Clears the screen, resets the cursor to (0, 0), and sets the default color.
 * This should be called once during kernel initialization.
 */
void vga_init(void);

/*
 * vga_clear - Clear the entire screen
 * 
 * Fills the screen with spaces using the current color and resets cursor to (0,0).
 */
void vga_clear(void);

/*
 * kprint - Print a null-terminated string to the screen
 * 
 * Parameters:
 *   str - Pointer to null-terminated string
 * 
 * Prints the string at the current cursor position using the current color.
 * Supports newline characters (\n) for line breaks.
 * Automatically scrolls if the text reaches the bottom of the screen.
 */
void kprint(const char *str);

/*
 * kprint_color - Print a string with a specific color
 * 
 * Parameters:
 *   str - Pointer to null-terminated string
 *   color - Color byte (format: [background << 4 | foreground])
 * 
 * Example: kprint_color("Error!", (COLOR_RED << 4) | COLOR_WHITE);
 */
void kprint_color(const char *str, uint8_t color);

/*
 * kputchar - Print a single character
 * 
 * Parameters:
 *   c - Character to print
 * 
 * Prints one character at the current cursor position.
 * Handles special characters: '\n' (newline), '\r' (carriage return).
 */
void kputchar(char c);

/*
 * vga_set_color - Set the current text color
 * 
 * Parameters:
 *   color - Color byte (format: [background << 4 | foreground])
 * 
 * All subsequent prints will use this color until changed.
 */
void vga_set_color(uint8_t color);

/*
 * vga_make_color - Create a color byte from foreground and background
 * 
 * Parameters:
 *   fg - Foreground color (0-15)
 *   bg - Background color (0-15)
 * 
 * Returns: Combined color byte
 * 
 * Example: uint8_t color = vga_make_color(COLOR_WHITE, COLOR_BLUE);
 */
static inline uint8_t vga_make_color(uint8_t fg, uint8_t bg) {
    return (bg << 4) | (fg & 0x0F);
}

#endif /* VGA_H */
