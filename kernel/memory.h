/* ============================================================================
 * memory.h - Memory Management Header for 27OS
 * ============================================================================
 * This header defines the interface for the kernel heap allocator.
 * Provides malloc/free-style memory allocation for kernel use.
 */

#ifndef MEMORY_H
#define MEMORY_H

#include <stdint.h>
#include <stddef.h>

/*
 * MEMORY LAYOUT CONFIGURATION
 * ===========================
 * The heap is a contiguous block of memory used for dynamic allocation.
 * 
 * Memory Map:
 *   0x000000 - 0x0FFFFF: Reserved (BIOS, bootloader, kernel code/data)
 *   0x100000 - 0x1FFFFF: Kernel heap (HEAP_START to HEAP_START + HEAP_SIZE)
 *   0x200000+: Stack and other memory
 * 
 * The heap uses a linked list of memory blocks, each with metadata.
 */

#define HEAP_START  0x100000   /* Heap starts at 1 MB (safe after kernel) */
#define HEAP_SIZE   0x100000   /* Heap size: 1 MB total */
#define PAGE_SIZE   0x1000     /* Page size: 4 KB (x86-64 standard) */

/*
 * Memory Block Structure
 * ======================
 * Each memory block consists of:
 *   1. Metadata header (struct mem_block_t)
 *   2. Usable memory area (returned to caller)
 * 
 * Layout in memory:
 *   [mem_block_t metadata][usable memory area]
 *   ^                     ^
 *   |                     |
 *   Block pointer         Pointer returned to user (via kmalloc)
 * 
 * The linked list connects all blocks (both free and allocated).
 */
typedef struct mem_block_t {
    uint32_t size;              /* Total size of this block (including metadata) */
    int is_free;                /* 1 = free, 0 = allocated */
    struct mem_block_t *next;   /* Pointer to next block in linked list */
} mem_block_t;

/* Size of the metadata structure */
#define BLOCK_METADATA_SIZE sizeof(mem_block_t)

/*
 * Memory Management Functions
 * ===========================
 */

/*
 * mem_init - Initialize the memory management system
 * 
 * Sets up the heap at HEAP_START with HEAP_SIZE bytes.
 * Creates the initial free block spanning the entire heap.
 * Must be called once during kernel initialization before any allocations.
 */
void mem_init(void);

/*
 * kmalloc - Allocate memory from the kernel heap
 * 
 * Parameters:
 *   size - Number of bytes to allocate
 * 
 * Returns:
 *   Pointer to allocated memory, or NULL if allocation fails
 * 
 * The allocated memory is NOT zeroed (similar to malloc).
 * Size is rounded up to PAGE_SIZE alignment for efficiency.
 * Uses first-fit algorithm: finds the first free block large enough.
 * 
 * Example:
 *   int *array = (int *)kmalloc(100 * sizeof(int));
 *   if (array == NULL) {
 *       // Handle allocation failure
 *   }
 */
void *kmalloc(uint32_t size);

/*
 * kfree - Free previously allocated memory
 * 
 * Parameters:
 *   ptr - Pointer to memory returned by kmalloc
 * 
 * Marks the block as free and merges with adjacent free blocks (coalescing).
 * Passing NULL is safe (no operation performed).
 * Passing an invalid pointer may corrupt the heap.
 * 
 * Example:
 *   kfree(array);
 *   array = NULL;  // Good practice to prevent use-after-free
 */
void kfree(void *ptr);

/*
 * kcalloc - Allocate and zero-initialize memory
 * 
 * Parameters:
 *   num - Number of elements
 *   size - Size of each element
 * 
 * Returns:
 *   Pointer to zeroed memory, or NULL if allocation fails
 * 
 * Similar to kmalloc but zeros the allocated memory.
 */
void *kcalloc(uint32_t num, uint32_t size);

/*
 * mem_stats - Display memory statistics
 * 
 * Prints information about heap usage:
 *   - Total heap size
 *   - Used memory
 *   - Free memory
 *   - Number of free blocks
 *   - Number of allocated blocks
 * 
 * Useful for debugging memory leaks and fragmentation.
 */
void mem_stats(void);

#endif /* MEMORY_H */