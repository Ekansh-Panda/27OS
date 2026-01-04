/* ============================================================================
 * memory.c - Memory Management Implementation for 27OS
 * ============================================================================
 * 
 * HEAP ALLOCATOR DESIGN
 * =====================
 * This is a simple first-fit heap allocator using an explicit free list.
 * 
 * Data Structure:
 *   - Singly linked list of memory blocks
 *   - Each block has metadata (size, free status, next pointer)
 *   - Blocks can be free or allocated
 * 
 * Allocation Strategy (First-Fit):
 *   1. Search the linked list from the beginning
 *   2. Find the first block that is free AND large enough
 *   3. If block is much larger than needed, split it
 *   4. Mark the block (or first part) as allocated
 *   5. Return pointer to usable memory (after metadata)
 * 
 * Deallocation Strategy:
 *   1. Mark the block as free
 *   2. Coalesce with adjacent free blocks (merge them)
 *   3. This reduces fragmentation
 * 
 * Memory Layout Example:
 *   [Block 1: 4KB, free][Block 2: 8KB, allocated][Block 3: 20KB, free]
 *   ^                  ^                         ^
 *   head               Block 1->next             Block 2->next
 * 
 * WHY PAGE_SIZE ALIGNMENT?
 * ========================
 * Aligning allocations to PAGE_SIZE (4KB) has several benefits:
 *   1. Simplifies future paging implementation
 *   2. Reduces fragmentation (fewer tiny blocks)
 *   3. Improves cache performance (aligned addresses)
 *   4. Makes block splitting/merging simpler
 * 
 * COALESCING (MERGING FREE BLOCKS)
 * =================================
 * When a block is freed, we check adjacent blocks:
 *   - If the next block is free, merge them into one larger block
 *   - This prevents fragmentation where we have many small free blocks
 *   
 * Example:
 *   Before: [Free 4KB][Allocated 4KB][Free 8KB]
 *   Free middle block: [Free 4KB][Free 4KB][Free 8KB]
 *   After coalescing: [Free 16KB]
 */

#include "memory.h"
#include "../drivers/vga.h"  /* For kprint in mem_stats */

/* Pointer to the head of the memory block linked list */
static mem_block_t *heap_head = NULL;

/* Flag to track if memory system is initialized */
static int mem_initialized = 0;

/*
 * UTILITY FUNCTIONS
 * =================
 */

/*
 * align_size - Round size up to the nearest multiple of PAGE_SIZE
 * 
 * Parameters:
 *   size - Size in bytes to align
 * 
 * Returns:
 *   Size aligned to PAGE_SIZE boundary
 * 
 * Example: align_size(5000) returns 8192 (2 * 4096)
 * 
 * Formula: ((size + PAGE_SIZE - 1) / PAGE_SIZE) * PAGE_SIZE
 * This is equivalent to rounding up to the nearest PAGE_SIZE.
 */
static uint32_t align_size(uint32_t size) {
    if (size == 0) {
        return PAGE_SIZE;  /* Minimum allocation is one page */
    }
    /* Round up to nearest PAGE_SIZE multiple */
    return ((size + PAGE_SIZE - 1) / PAGE_SIZE) * PAGE_SIZE;
}

/*
 * get_block_from_ptr - Get the metadata block from a user pointer
 * 
 * Parameters:
 *   ptr - Pointer returned by kmalloc
 * 
 * Returns:
 *   Pointer to the mem_block_t metadata structure
 * 
 * When kmalloc returns a pointer, it points to the usable memory area.
 * The metadata is stored just before this pointer in memory.
 * 
 * Memory layout:
 *   [mem_block_t metadata][usable memory]
 *   ^                     ^
 *   |                     ptr (returned by kmalloc)
 *   |
 *   ptr - BLOCK_METADATA_SIZE (this function's return value)
 */
static mem_block_t *get_block_from_ptr(void *ptr) {
    if (ptr == NULL) {
        return NULL;
    }
    /* Subtract metadata size to get to the block header */
    return (mem_block_t *)((char *)ptr - BLOCK_METADATA_SIZE);
}

/*
 * validate_block - Check if a block pointer is valid
 * 
 * Parameters:
 *   block - Block to validate
 * 
 * Returns:
 *   1 if valid, 0 if invalid
 * 
 * Validates that:
 *   - Block is not NULL
 *   - Block is within heap bounds
 *   - Block size is reasonable
 */
static int validate_block(mem_block_t *block) {
    if (block == NULL) {
        return 0;
    }
    
    uintptr_t block_addr = (uintptr_t)block;
    uintptr_t heap_start = HEAP_START;
    uintptr_t heap_end = HEAP_START + HEAP_SIZE;
    
    /* Check if block is within heap bounds */
    if (block_addr < heap_start || block_addr >= heap_end) {
        return 0;
    }
    
    /* Check if size is reasonable */
    if (block->size == 0 || block->size > HEAP_SIZE) {
        return 0;
    }
    
    return 1;
}

/*
 * MEMORY MANAGEMENT CORE FUNCTIONS
 * =================================
 */

/*
 * mem_init - Initialize the heap allocator
 * 
 * Sets up the heap with a single large free block.
 * This block spans the entire heap area.
 */
void mem_init(void) {
    if (mem_initialized) {
        return;  /* Already initialized */
    }
    
    /* Initialize the first block at HEAP_START */
    heap_head = (mem_block_t *)HEAP_START;
    
    /* Set up the initial free block spanning entire heap */
    heap_head->size = HEAP_SIZE;
    heap_head->is_free = 1;
    heap_head->next = NULL;
    
    mem_initialized = 1;
}

/*
 * split_block - Split a large free block into two blocks
 * 
 * Parameters:
 *   block - Block to split
 *   size - Size needed for the first block (including metadata)
 * 
 * When we find a free block that's much larger than needed, we split it:
 *   [Large free block] -> [Allocated block][Remaining free block]
 * 
 * This prevents wasting memory when small allocations are made in large blocks.
 */
static void split_block(mem_block_t *block, uint32_t size) {
    /* Only split if the remaining space can hold metadata + at least one page */
    uint32_t remaining_size = block->size - size;
    
    if (remaining_size > BLOCK_METADATA_SIZE + PAGE_SIZE) {
        /* Create new block in the remaining space */
        mem_block_t *new_block = (mem_block_t *)((char *)block + size);
        new_block->size = remaining_size;
        new_block->is_free = 1;
        new_block->next = block->next;
        
        /* Update current block */
        block->size = size;
        block->next = new_block;
    }
}

/*
 * kmalloc - Allocate memory from the heap
 * 
 * Algorithm:
 *   1. Validate input (size > 0, heap initialized)
 *   2. Align size to PAGE_SIZE
 *   3. Add metadata size to required size
 *   4. Search for first free block large enough (first-fit)
 *   5. If block is too large, split it
 *   6. Mark block as allocated
 *   7. Return pointer to usable memory (after metadata)
 */
void *kmalloc(uint32_t size) {
    /* Safety checks */
    if (!mem_initialized) {
        return NULL;  /* Memory system not initialized */
    }
    
    if (size == 0) {
        return NULL;  /* Cannot allocate zero bytes */
    }
    
    /* Align size to PAGE_SIZE for efficiency */
    uint32_t aligned_size = align_size(size);
    
    /* Total size needed: user data + metadata */
    uint32_t total_size = aligned_size + BLOCK_METADATA_SIZE;
    
    /* Search for a suitable free block (first-fit) */
    mem_block_t *current = heap_head;
    
    while (current != NULL) {
        /* Check if this block is free and large enough */
        if (current->is_free && current->size >= total_size) {
            /* Found a suitable block! */
            
            /* Split the block if it's much larger than needed */
            split_block(current, total_size);
            
            /* Mark block as allocated */
            current->is_free = 0;
            
            /* Return pointer to usable memory (after metadata) */
            return (void *)((char *)current + BLOCK_METADATA_SIZE);
        }
        
        /* Move to next block */
        current = current->next;
    }
    
    /* No suitable block found - out of memory */
    return NULL;
}

/*
 * coalesce - Merge adjacent free blocks
 * 
 * Parameters:
 *   block - Starting block to coalesce from
 * 
 * Walks through the list and merges consecutive free blocks.
 * This reduces fragmentation and creates larger free blocks.
 * 
 * Example:
 *   Before: [Free 4KB] -> [Free 8KB] -> [Allocated 4KB] -> [Free 4KB]
 *   After:  [Free 12KB] -> [Allocated 4KB] -> [Free 4KB]
 */
static void coalesce(mem_block_t *block) {
    if (block == NULL || !block->is_free) {
        return;
    }
    
    /* Merge with next blocks while they are free */
    while (block->next != NULL && block->next->is_free) {
        mem_block_t *next_block = block->next;
        
        /* Validate next block before merging */
        if (!validate_block(next_block)) {
            break;
        }
        
        /* Merge: extend current block to include next block */
        block->size += next_block->size;
        block->next = next_block->next;
        
        /* next_block is now part of block, no need to modify it */
    }
}

/*
 * kfree - Free allocated memory
 * 
 * Algorithm:
 *   1. Validate pointer
 *   2. Get metadata block from user pointer
 *   3. Validate block
 *   4. Check for double-free
 *   5. Mark block as free
 *   6. Coalesce with adjacent free blocks
 */
void kfree(void *ptr) {
    /* NULL pointer is safe to free (no-op) */
    if (ptr == NULL) {
        return;
    }
    
    /* Get the block metadata */
    mem_block_t *block = get_block_from_ptr(ptr);
    
    /* Validate the block */
    if (!validate_block(block)) {
        /* Invalid pointer - this is a serious error */
        /* In a real OS, we might panic here */
        return;
    }
    
    /* Check for double-free */
    if (block->is_free) {
        /* Block is already free - double-free detected! */
        /* In a real OS, we might panic here */
        return;
    }
    
    /* Mark block as free */
    block->is_free = 1;
    
    /* Coalesce this block with adjacent free blocks */
    coalesce(block);
    
    /* Also try to coalesce from the beginning to catch previous blocks */
    mem_block_t *current = heap_head;
    while (current != NULL && current->next != NULL) {
        if (current->is_free) {
            coalesce(current);
        }
        current = current->next;
    }
}

/*
 * kcalloc - Allocate and zero-initialize memory
 * 
 * Parameters:
 *   num - Number of elements
 *   size - Size of each element
 * 
 * Returns:
 *   Pointer to zeroed memory, or NULL on failure
 * 
 * Similar to standard calloc: allocates num * size bytes and zeros them.
 */
void *kcalloc(uint32_t num, uint32_t size) {
    /* Check for overflow in multiplication */
    if (num != 0 && size > UINT32_MAX / num) {
        return NULL;  /* Would overflow */
    }
    
    uint32_t total_size = num * size;
    
    /* Allocate memory */
    void *ptr = kmalloc(total_size);
    
    if (ptr == NULL) {
        return NULL;
    }
    
    /* Zero the memory */
    char *byte_ptr = (char *)ptr;
    for (uint32_t i = 0; i < total_size; i++) {
        byte_ptr[i] = 0;
    }
    
    return ptr;
}

/*
 * mem_stats - Display heap statistics
 * 
 * Walks through all blocks and calculates:
 *   - Total used memory
 *   - Total free memory
 *   - Number of free blocks (fragmentation indicator)
 *   - Number of allocated blocks
 */
void mem_stats(void) {
    if (!mem_initialized) {
        kprint("Memory system not initialized.\n");
        return;
    }
    
    uint32_t total_free = 0;
    uint32_t total_used = 0;
    uint32_t num_free_blocks = 0;
    uint32_t num_allocated_blocks = 0;
    
    mem_block_t *current = heap_head;
    
    /* Walk through all blocks and collect statistics */
    while (current != NULL) {
        if (!validate_block(current)) {
            kprint("ERROR: Corrupted heap detected!\n");
            return;
        }
        
        if (current->is_free) {
            total_free += current->size;
            num_free_blocks++;
        } else {
            total_used += current->size;
            num_allocated_blocks++;
        }
        
        current = current->next;
    }
    
    /* Display statistics */
    kprint("\n=== Memory Statistics ===\n");
    kprint("Heap Start: 0x");
    // Note: In a real implementation, you'd want a kprint_hex function
    kprint("\n");
    
    kprint("Total Heap Size: ");
    // Convert numbers to strings and print
    // For now, just print descriptive text
    kprint("1 MB\n");
    
    kprint("Used Memory: ");
    // Print total_used
    kprint("\n");
    
    kprint("Free Memory: ");
    // Print total_free
    kprint("\n");
    
    kprint("Allocated Blocks: ");
    // Print num_allocated_blocks
    kprint("\n");
    
    kprint("Free Blocks: ");
    // Print num_free_blocks
    kprint("\n");
    
    /* Calculate fragmentation percentage */
    if (num_free_blocks > 1) {
        kprint("Warning: Heap fragmentation detected (");
        // Print num_free_blocks
        kprint(" free blocks)\n");
    }
    
    kprint("=========================\n\n");
}