ARCH := x86_64
KERNEL_TARGET := $(ARCH)-unknown-none

# Toolchain
NASM := nasm
LD := ld
CARGO := cargo
GRUB_MKRESCUE := grub-mkrescue
QEMU := qemu-system-x86_64

# Paths
BOOT_ASM := boot/boot.asm
BOOT_OBJ := build/boot.o
LINKER_SCRIPT := linker.ld
RUST_LIB := target/$(KERNEL_TARGET)/release/libkernel_27os.a
KERNEL_ELF := build/27os.elf
ISO_DIR := build/isofiles
OS_ISO := build/27OS.iso

.PHONY: all build kernel bootloader link iso run run-display debug clean

all: build

build: iso
	@echo "========================================="
	@echo "  27OS Build Complete: $(OS_ISO)"
	@echo "========================================="

# Compile the Rust microkernel into a static library
kernel:
	@echo "[RUST] Compiling 27OS Microkernel..."
	$(CARGO) build --target $(KERNEL_TARGET) --release

# Assemble the Multiboot2 bootloader
bootloader:
	@echo "[NASM] Assembling Stage-1 Bootloader..."
	@mkdir -p build
	$(NASM) -f elf64 $(BOOT_ASM) -o $(BOOT_OBJ)

# Link boot object + Rust static library into a single ELF kernel
link: kernel bootloader
	@echo "[LD] Linking 27OS Kernel ELF..."
	$(LD) -n -o $(KERNEL_ELF) -T $(LINKER_SCRIPT) $(BOOT_OBJ) $(RUST_LIB)

# Create a bootable ISO using GRUB (required for Multiboot2 framebuffer)
iso: link
	@echo "[GRUB] Creating bootable ISO..."
	@mkdir -p $(ISO_DIR)/boot/grub
	cp $(KERNEL_ELF) $(ISO_DIR)/boot/27os.elf
	@echo 'set timeout=0'                       >  $(ISO_DIR)/boot/grub/grub.cfg
	@echo 'set default=0'                       >> $(ISO_DIR)/boot/grub/grub.cfg
	@echo 'set gfxpayload=1024x768x32'          >> $(ISO_DIR)/boot/grub/grub.cfg
	@echo ''                                    >> $(ISO_DIR)/boot/grub/grub.cfg
	@echo 'menuentry "27OS v0.1.0" {'           >> $(ISO_DIR)/boot/grub/grub.cfg
	@echo '    multiboot2 /boot/27os.elf'       >> $(ISO_DIR)/boot/grub/grub.cfg
	@echo '    boot'                            >> $(ISO_DIR)/boot/grub/grub.cfg
	@echo '}'                                   >> $(ISO_DIR)/boot/grub/grub.cfg
	$(GRUB_MKRESCUE) -o $(OS_ISO) $(ISO_DIR) 2>/dev/null

# Boot 27OS in QEMU with serial output piped to terminal (headless)
run: build
	@echo "[QEMU] Booting 27OS..."
	$(QEMU) -cdrom $(OS_ISO) -serial stdio -display none -no-reboot -no-shutdown

# Boot 27OS in QEMU with VGA window visible (to see the Shattered GUI)
run-display: build
	@echo "[QEMU] Booting 27OS (with display)..."
	$(QEMU) -cdrom $(OS_ISO) -serial stdio -no-reboot -no-shutdown

# Debug mode: QEMU pauses at start, waiting for GDB on port 1234
debug: build
	@echo "[QEMU] Starting 27OS in Debug Mode (GDB on port 1234)..."
	$(QEMU) -cdrom $(OS_ISO) -serial stdio -display none -s -S -no-reboot -no-shutdown

clean:
	$(CARGO) clean
	rm -rf build/
