/* 27OS Linker Script — Multiboot2 Compliant
 *
 * GRUB requires the Multiboot2 header to appear within the first 32KB of the
 * binary. We place .multiboot_header first, followed by .boot (32-bit trampoline),
 * then the standard 64-bit sections.
 *
 * The kernel is loaded at physical address 1MB (0x100000), which is the standard
 * location for Multiboot-loaded kernels above the legacy BIOS region.
 */

ENTRY(_start)

SECTIONS
{
    . = 1M;

    /* Multiboot2 header — MUST be within first 32KB */
    .multiboot_header : ALIGN(8)
    {
        KEEP(*(.multiboot_header))
    }

    /* 32-bit bootstrap code (boot.asm _start through long_mode_start) */
    .boot : ALIGN(4096)
    {
        *(.boot)
    }

    /* 64-bit kernel code */
    .text : ALIGN(4096)
    {
        *(.text .text.*)
    }

    /* Read-only data */
    .rodata : ALIGN(4096)
    {
        *(.rodata .rodata.*)
    }

    /* Initialized read-write data */
    .data : ALIGN(4096)
    {
        *(.data .data.*)
    }

    /* Uninitialized data (zeroed by loader) */
    .bss : ALIGN(4096)
    {
        __bss_start = .;
        *(COMMON)
        *(.bss .bss.*)
        __bss_end = .;
    }

    /* Symbol marking the end of the kernel image — used by the allocator
     * to know where free physical memory begins. */
    __kernel_end = .;
}
