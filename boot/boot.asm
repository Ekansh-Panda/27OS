; boot.asm - Multiboot2-compliant bootloader for 27OS
; This file handles the initial boot process and transitions from 32-bit to 64-bit mode

; ============================================================================
; MULTIBOOT2 HEADER
; ============================================================================
; The Multiboot2 header tells GRUB that this is a bootable kernel image.
; GRUB will load the kernel into memory and pass control to our entry point.

section .multiboot_header
header_start:
    ; Multiboot2 magic number - identifies this as a Multiboot2 kernel
    dd 0xe85250d6                ; Magic number (required)
    
    ; Architecture: 0 = 32-bit protected mode of i386
    dd 0                         ; Architecture (0 = i386)
    
    ; Header length (from header_start to header_end)
    dd header_end - header_start
    
    ; Checksum: -(magic + architecture + header_length)
    ; This ensures the sum of magic, arch, length, and checksum equals zero
    dd 0x100000000 - (0xe85250d6 + 0 + (header_end - header_start))
    
    ; End tag - required to terminate the header
    dw 0    ; type
    dw 0    ; flags
    dd 8    ; size
header_end:

; ============================================================================
; BSS SECTION - Uninitialized Data
; ============================================================================
; This section reserves space for the stack and page tables we'll need

section .bss
align 4096

; Page tables for 64-bit mode
; We need these to set up virtual memory before entering long mode
p4_table:
    resb 4096    ; Page-Map Level-4 Table (PML4)
p3_table:
    resb 4096    ; Page-Directory Pointer Table (PDPT)
p2_table:
    resb 4096    ; Page-Directory Table (PDT)

; Stack space - grows downward from stack_top
stack_bottom:
    resb 16384   ; 16 KB stack
stack_top:

; ============================================================================
; DATA SECTION - Initialized Data
; ============================================================================
section .data

; Global Descriptor Table (GDT) for 64-bit mode
; The GDT defines memory segments. In 64-bit mode, segmentation is largely
; ignored, but we still need a valid GDT with code and data segments.
align 16
gdt64:
    ; Null descriptor (required as first entry)
    dq 0x0000000000000000
    
    ; Code segment descriptor (64-bit)
    ; Base: 0, Limit: 0xFFFFF (ignored in 64-bit)
    ; Flags: Present, DPL 0, Executable, 64-bit
    dq 0x00209A0000000000    ; Code: executable, readable, 64-bit
    
    ; Data segment descriptor (64-bit)
    ; Base: 0, Limit: 0xFFFFF (ignored in 64-bit)
    ; Flags: Present, DPL 0, Writable
    dq 0x0000920000000000    ; Data: writable, 64-bit

gdt64_pointer:
    dw gdt64_pointer - gdt64 - 1    ; GDT size (limit)
    dq gdt64                         ; GDT base address

; ============================================================================
; TEXT SECTION - Code
; ============================================================================
section .text
bits 32                      ; GRUB boots us in 32-bit protected mode

global _start                ; Make _start visible to the linker
extern kernel_main           ; kernel_main is defined in C code

_start:
    ; GRUB has loaded us and we're now in 32-bit protected mode
    ; EBX contains the physical address of the Multiboot2 information structure
    
    ; Set up the stack pointer
    ; The stack grows downward, so we point ESP to the top
    mov esp, stack_top
    
    ; Save Multiboot2 info pointer (we might want to pass it to the kernel)
    mov edi, ebx
    
    ; Now we need to:
    ; 1. Check if CPU supports 64-bit mode
    ; 2. Set up paging
    ; 3. Enable 64-bit mode
    ; 4. Jump to 64-bit code
    
    call check_multiboot
    call check_cpuid
    call check_long_mode
    call setup_page_tables
    call enable_paging
    
    ; Load the 64-bit GDT
    lgdt [gdt64_pointer]
    
    ; Jump to 64-bit code
    ; We do a far jump to reload CS with the 64-bit code segment
    jmp 0x08:long_mode_start    ; 0x08 is offset to code segment in GDT

; ----------------------------------------------------------------------------
; check_multiboot: Verify we were loaded by a Multiboot2 bootloader
; ----------------------------------------------------------------------------
check_multiboot:
    ; GRUB sets EAX to 0x36d76289 (Multiboot2 magic value)
    cmp eax, 0x36d76289
    jne .no_multiboot
    ret
.no_multiboot:
    mov al, "0"
    jmp error

; ----------------------------------------------------------------------------
; check_cpuid: Check if CPUID instruction is supported
; ----------------------------------------------------------------------------
check_cpuid:
    ; Try to flip the ID bit (bit 21) in the FLAGS register
    ; If we can flip it, CPUID is available
    
    ; Copy FLAGS to EAX via stack
    pushfd
    pop eax
    
    ; Save original FLAGS in ECX
    mov ecx, eax
    
    ; Flip the ID bit
    xor eax, 1 << 21
    
    ; Copy EAX to FLAGS via stack
    push eax
    popfd
    
    ; Read FLAGS back
    pushfd
    pop eax
    
    ; Restore FLAGS from saved copy
    push ecx
    popfd
    
    ; Compare - if they're equal, CPUID isn't supported
    cmp eax, ecx
    je .no_cpuid
    ret
.no_cpuid:
    mov al, "1"
    jmp error

; ----------------------------------------------------------------------------
; check_long_mode: Check if CPU supports 64-bit long mode
; ----------------------------------------------------------------------------
check_long_mode:
    ; Use CPUID to check for long mode support
    
    ; Check if extended CPUID functions are available
    mov eax, 0x80000000
    cpuid
    cmp eax, 0x80000001
    jb .no_long_mode
    
    ; Check if long mode is available (bit 29 of EDX)
    mov eax, 0x80000001
    cpuid
    test edx, 1 << 29
    jz .no_long_mode
    ret
.no_long_mode:
    mov al, "2"
    jmp error

; ----------------------------------------------------------------------------
; setup_page_tables: Create identity-mapped page tables for first 2MB
; ----------------------------------------------------------------------------
setup_page_tables:
    ; We'll create a simple identity mapping for the first 2MB of memory
    ; This means virtual address X maps to physical address X
    
    ; Map P4[0] -> P3
    mov eax, p3_table
    or eax, 0b11         ; Set present and writable bits
    mov [p4_table], eax
    
    ; Map P3[0] -> P2
    mov eax, p2_table
    or eax, 0b11         ; Set present and writable bits
    mov [p3_table], eax
    
    ; Map each P2 entry to a 2MB page
    mov ecx, 0           ; Counter
.map_p2_table:
    mov eax, 0x200000    ; 2MB page size
    mul ecx              ; EAX = page address (ECX * 2MB)
    or eax, 0b10000011   ; Set present, writable, and huge page bits
    mov [p2_table + ecx * 8], eax
    
    inc ecx
    cmp ecx, 512         ; Map 512 entries (512 * 2MB = 1GB)
    jne .map_p2_table
    
    ret

; ----------------------------------------------------------------------------
; enable_paging: Enable PAE paging and long mode
; ----------------------------------------------------------------------------
enable_paging:
    ; Load P4 table address into CR3
    mov eax, p4_table
    mov cr3, eax
    
    ; Enable PAE (Physical Address Extension) in CR4
    mov eax, cr4
    or eax, 1 << 5       ; Set PAE bit
    mov cr4, eax
    
    ; Enable long mode in the EFER MSR (Model Specific Register)
    mov ecx, 0xC0000080  ; EFER MSR number
    rdmsr                ; Read MSR into EAX
    or eax, 1 << 8       ; Set Long Mode bit
    wrmsr                ; Write back to MSR
    
    ; Enable paging in CR0
    mov eax, cr0
    or eax, 1 << 31      ; Set paging bit
    or eax, 1 << 16      ; Set write protect bit
    mov cr0, eax
    
    ret

; ----------------------------------------------------------------------------
; error: Display error code and hang
; ----------------------------------------------------------------------------
error:
    ; Print "ERR: X" to VGA buffer at 0xb8000
    ; AL contains error code character
    mov dword [0xb8000], 0x4f524f45    ; "ER" in red
    mov dword [0xb8004], 0x4f3a4f52    ; "R:" in red
    mov dword [0xb8008], 0x4f204f20    ; "  " in red
    mov byte [0xb800a], al
    mov byte [0xb800b], 0x4f           ; Red background
    
    ; Hang the CPU
    cli                  ; Clear interrupts
    hlt                  ; Halt the CPU
    jmp error            ; If somehow we continue, loop back to hlt

; ============================================================================
; 64-BIT CODE SECTION
; ============================================================================
bits 64                  ; Now we're in 64-bit mode!

long_mode_start:
    ; We're now in 64-bit long mode!
    
    ; Clear segment registers (not used in 64-bit mode, but good practice)
    mov ax, 0x10         ; 0x10 is offset to data segment in GDT
    mov ss, ax           ; Stack segment
    mov ds, ax           ; Data segment
    mov es, ax           ; Extra segment
    mov fs, ax           ; FS segment
    mov gs, ax           ; GS segment
    
    ; Set up the stack at 0x200000 as required
    mov rsp, 0x200000
    
    ; Call the kernel main function
    ; RDI still contains the Multiboot2 info pointer from earlier
    call kernel_main
    
    ; If kernel_main returns, hang the CPU
    cli                  ; Clear interrupts
    hlt                  ; Halt the CPU
.hang:
    jmp .hang            ; Loop forever if we somehow continue