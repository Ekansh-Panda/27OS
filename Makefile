# 27OS Makefile
# Build the complete operating system

CC := gcc
LD := ld
NASM := nasm
GRUB_MKRESCUE := grub-mkrescue

# Compiler flags
CFLAGS := -ffreestanding -fno-builtin -fno-stack-protector -Wall -Wextra -m64
LDFLAGS := -T build/link.ld -melf_x86_64
NASMFLAGS := -f elf64

# Directories
BUILD_DIR := build
SRC_DIR := .
OBJ_DIR := $(BUILD_DIR)/obj

# Source files
BOOT_SRC := boot/boot.asm
KERNEL_SRC := kernel/kernel.c
VGA_SRC := drivers/vga.c
MEMORY_SRC := kernel/memory.c
LIBC_SRC := libc/stdio.c libc/string.c libc/stdlib.c libc/ctype.c
INTERRUPT_SRC := kernel/interrupt.c
KEYBOARD_SRC := drivers/keyboard.c
SHELL_SRC := shell/shell.c shell/builtins.c
FILESYSTEM_SRC := drivers/disk.c filesystem/fat32.c filesystem/inode.c
PROCESS_SRC := kernel/process.c kernel/pit.c

# Object files
BOOT_OBJ := $(OBJ_DIR)/boot.o
KERNEL_OBJ := $(OBJ_DIR)/kernel.o
VGA_OBJ := $(OBJ_DIR)/vga.o
MEMORY_OBJ := $(OBJ_DIR)/memory.o
LIBC_OBJS := $(patsubst %.c,$(OBJ_DIR)/%.o,$(notdir $(LIBC_SRC)))
INTERRUPT_OBJ := $(OBJ_DIR)/interrupt.o
KEYBOARD_OBJ := $(OBJ_DIR)/keyboard.o
SHELL_OBJS := $(patsubst %.c,$(OBJ_DIR)/%.o,$(notdir $(SHELL_SRC)))
FILESYSTEM_OBJS := $(patsubst %.c,$(OBJ_DIR)/%.o,$(notdir $(FILESYSTEM_SRC)))
PROCESS_OBJS := $(patsubst %.c,$(OBJ_DIR)/%.o,$(notdir $(PROCESS_SRC)))

# For Phase 1, comment out later phase files
PHASE1_OBJS := $(BOOT_OBJ) $(KERNEL_OBJ) $(VGA_OBJ) $(MEMORY_OBJ) $(LIBC_OBJS)

# For now, just Phase 1
ALL_OBJS := $(PHASE1_OBJS)

# Output files
KERNEL_ELF := $(BUILD_DIR)/27os.elf
KERNEL_BIN := $(BUILD_DIR)/27os.bin
ISO_FILE := $(BUILD_DIR)/27os.iso

# Default target
.PHONY: all clean iso qemu help

all: $(KERNEL_ELF)
	@echo "✅ 27OS kernel built successfully!"

# Create build directories
$(BUILD_DIR):
	@mkdir -p $(BUILD_DIR)
	@mkdir -p $(OBJ_DIR)

# Bootloader
$(BOOT_OBJ): boot/boot.asm | $(BUILD_DIR)
	@echo "🔨 Assembling bootloader..."
	@$(NASM) $(NASMFLAGS) boot/boot.asm -o $(BOOT_OBJ)

# Kernel
$(KERNEL_OBJ): kernel/kernel.c | $(BUILD_DIR)
	@echo "🔨 Compiling kernel..."
	@$(CC) $(CFLAGS) -c kernel/kernel.c -o $(KERNEL_OBJ)

# VGA Driver
$(OBJ_DIR)/vga.o: drivers/vga.c | $(BUILD_DIR)
	@echo "🔨 Compiling VGA driver..."
	@$(CC) $(CFLAGS) -c drivers/vga.c -o $(OBJ_DIR)/vga.o

# Memory Manager
$(MEMORY_OBJ): kernel/memory.c | $(BUILD_DIR)
	@echo "🔨 Compiling memory manager..."
	@$(CC) $(CFLAGS) -c kernel/memory.c -o $(MEMORY_OBJ)

# Libc functions
$(OBJ_DIR)/stdio.o: libc/stdio.c | $(BUILD_DIR)
	@echo "🔨 Compiling stdio..."
	@$(CC) $(CFLAGS) -c libc/stdio.c -o $(OBJ_DIR)/stdio.o

$(OBJ_DIR)/string.o: libc/string.c | $(BUILD_DIR)
	@echo "🔨 Compiling string..."
	@$(CC) $(CFLAGS) -c libc/string.c -o $(OBJ_DIR)/string.o

$(OBJ_DIR)/stdlib.o: libc/stdlib.c | $(BUILD_DIR)
	@echo "🔨 Compiling stdlib..."
	@$(CC) $(CFLAGS) -c libc/stdlib.c -o $(OBJ_DIR)/stdlib.o

$(OBJ_DIR)/ctype.o: libc/ctype.c | $(BUILD_DIR)
	@echo "🔨 Compiling ctype..."
	@$(CC) $(CFLAGS) -c libc/ctype.c -o $(OBJ_DIR)/ctype.o

# Link kernel
$(KERNEL_ELF): $(ALL_OBJS)
	@echo "🔗 Linking kernel..."
	@$(LD) $(LDFLAGS) -o $(KERNEL_ELF) $(ALL_OBJS)
	@echo "✅ Kernel linked successfully!"

# Create ISO
iso: $(KERNEL_ELF)
	@echo "📀 Creating ISO image..."
	@mkdir -p $(BUILD_DIR)/isodir/boot/grub
	@cp $(KERNEL_ELF) $(BUILD_DIR)/isodir/boot/
	@cp build/grub.cfg $(BUILD_DIR)/isodir/boot/grub/
	@$(GRUB_MKRESCUE) -o $(ISO_FILE) $(BUILD_DIR)/isodir
	@echo "✅ ISO created: $(ISO_FILE)"

# Run in QEMU
qemu: iso
	@echo "🎮 Starting QEMU..."
	@qemu-system-x86_64 -cdrom $(ISO_FILE) -m 256M

# Clean build artifacts
clean:
	@echo "🧹 Cleaning build artifacts..."
	@rm -rf $(BUILD_DIR)
	@echo "✅ Clean complete!"

# Help
help:
	@echo "27OS Build System"
	@echo "================="
	@echo "make all       - Build kernel (Phase 1)"
	@echo "make iso       - Create bootable ISO"
	@echo "make qemu      - Build and run in QEMU"
	@echo "make clean     - Remove build artifacts"
	@echo "make help      - Show this message"
