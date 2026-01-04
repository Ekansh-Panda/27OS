/*
 * kernel.c - Main kernel entry point for 27OS
 * 
 * This file contains the kernel_main() function, which is the first C function
 * called by the bootloader after it sets up the CPU in 64-bit mode.
 * 
 * The bootloader (boot.asm) performs the following before calling kernel_main:
 *   1. Loads the kernel using GRUB (Multiboot2)
 *   2. Switches from 32-bit to 64-bit mode
 *   3. Sets up page tables and enables paging
 *   4. Sets up a stack at 0x200000
 *   5. Calls kernel_main() with RDI pointing to Multiboot2 info
 */

#include <stdint.h>
#include "drivers/vga.h"
#include "kernel/memory.h"

/*
 * ============================================================================
 * MULTIBOOT2 STRUCTURES
 * ============================================================================
 * These structures allow us to parse information passed from GRUB.
 * GRUB provides details about memory layout, loaded modules, command line, etc.
 */

/* Multiboot2 tag types - used to identify different information blocks */
#define MULTIBOOT_TAG_TYPE_END              0
#define MULTIBOOT_TAG_TYPE_CMDLINE          1
#define MULTIBOOT_TAG_TYPE_BOOT_LOADER_NAME 2
#define MULTIBOOT_TAG_TYPE_MODULE           3
#define MULTIBOOT_TAG_TYPE_BASIC_MEMINFO    4
#define MULTIBOOT_TAG_TYPE_BOOTDEV          5
#define MULTIBOOT_TAG_TYPE_MMAP             6
#define MULTIBOOT_TAG_TYPE_FRAMEBUFFER      8

/* Base structure for all Multiboot2 tags */
struct multiboot_tag {
    uint32_t type;    /* Type of this tag */
    uint32_t size;    /* Size of this tag in bytes */
};

/* Main Multiboot2 information structure passed by GRUB */
struct multiboot_info {
    uint32_t total_size;     /* Total size of Multiboot info structure */
    uint32_t reserved;       /* Always 0 */
    struct multiboot_tag tags[0];  /* Array of tags follows */
};

/* Memory map entry - describes a region of physical memory */
struct multiboot_mmap_entry {
    uint64_t addr;     /* Starting physical address */
    uint64_t len;      /* Length of region in bytes */
    uint32_t type;     /* Type: 1=available, 2=reserved, 3=ACPI, 4=NVS, 5=bad */
    uint32_t zero;     /* Reserved, must be zero */
} __attribute__((packed));

/* Memory map tag - contains array of memory regions */
struct multiboot_tag_mmap {
    uint32_t type;           /* MULTIBOOT_TAG_TYPE_MMAP */
    uint32_t size;           /* Size of this tag */
    uint32_t entry_size;     /* Size of each mmap entry */
    uint32_t entry_version;  /* Version of mmap entries */
    struct multiboot_mmap_entry entries[0];  /* Array of memory map entries */
};

/* Basic memory info tag - simple memory size information */
struct multiboot_tag_basic_meminfo {
    uint32_t type;      /* MULTIBOOT_TAG_TYPE_BASIC_MEMINFO */
    uint32_t size;      /* Size of this tag */
    uint32_t mem_lower; /* Amount of lower memory in KB (0-640KB) */
    uint32_t mem_upper; /* Amount of upper memory in KB (1MB+) */
};

/* Typedef for convenience */
typedef struct multiboot_info multiboot_info_t;

/*
 * ============================================================================
 * KERNEL MAIN FUNCTION
 * ============================================================================
 */

/*
 * kernel_main - The entry point for the 27OS kernel
 * 
 * This function is called directly by the bootloader after it has:
 *   - Initialized the CPU in 64-bit long mode
 *   - Set up page tables and enabled paging
 *   - Configured the stack pointer
 * 
 * The __attribute__((noreturn)) tells the compiler that this function never
 * returns to its caller. This is important because:
 *   1. There's nowhere to return to (the bootloader doesn't expect a return)
 *   2. It allows the compiler to optimize accordingly
 *   3. It prevents warnings about missing return statements
 * 
 * This function must NOT be declared static because the bootloader needs to
 * find its symbol during the linking phase.
 * 
 * Parameters: None (the Multiboot2 info pointer is available if needed)
 * Returns: Never returns (infinite loop at the end)
 */
void kernel_main(void) __attribute__((noreturn));

void kernel_main(void) {
    /*
     * INITIALIZATION PHASE
     * 
     * We initialize subsystems in a specific order:
     *   1. VGA display - so we can output messages
     *   2. Memory manager - so we can allocate memory
     *   3. Other subsystems can be added here later
     */
    
    /* Initialize the VGA text mode display (80x25 characters) */
    /* This sets up the VGA buffer at 0xB8000 for text output */
    vga_init();
    
    /* Clear screen and print welcome message */
    vga_clear();
    kprint("27OS Kernel v0.1\n");
    kprint("================\n\n");
    
    /* Initialize the memory management system */
    /* This sets up page frame allocator and heap */
    kprint("Initializing memory management...\n");
    mem_init();
    kprint("Memory initialized successfully.\n\n");
    
    /* Display boot message */
    kprint("Welcome to 27OS!\n");
    kprint("Kernel loaded and running in 64-bit mode.\n\n");
    
    /* Display system status */
    kprint("System Status:\n");
    kprint("  - CPU: x86-64 (Long Mode)\n");
    kprint("  - VGA: Text Mode 80x25\n");
    kprint("  - Memory: Initialized\n\n");
    
    kprint("Kernel initialization complete.\n");
    kprint("System ready.\n\n");
    
    /*
     * MAIN KERNEL LOOP
     * 
     * For now, we just enter an infinite loop. In a real OS, this is where
     * we would:
     *   - Set up interrupt handlers
     *   - Initialize device drivers
     *   - Start the scheduler
     *   - Launch the init process
     *   - Enter the main kernel loop (handling interrupts, scheduling, etc.)
     * 
     * The loop is necessary because:
     *   1. We marked this function as noreturn
     *   2. The kernel should never exit
     *   3. We need to keep the CPU running
     * 
     * Later, this will be replaced with proper interrupt handling and
     * task scheduling, but for now we just halt the CPU and wait for
     * interrupts (which we haven't enabled yet, so it just stops).
     */
    
    kprint("Entering idle loop...\n");
    
    /* Infinite loop - kernel never exits */
    for (;;) {
        /* 
         * HLT instruction puts the CPU in a low-power state until
         * the next interrupt arrives. Since we haven't set up interrupts
         * yet, this effectively stops the CPU.
         * 
         * In a real OS, this would be:
         *   - The idle task in the scheduler
         *   - CPU wakes up on interrupts (timer, keyboard, etc.)
         *   - Scheduler runs and switches to another task
         */
        __asm__ volatile ("hlt");
    }
    
    /*
     * We never reach this point because of the infinite loop above.
     * The noreturn attribute tells the compiler this is intentional.
     */
}