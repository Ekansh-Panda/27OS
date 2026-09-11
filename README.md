# 27OS - A Humble Journey to the Hardware

First and foremost, I want to express my deepest respect for the titans of operating systems—Linux, Windows, macOS, BSD, and all the incredible engineering that has gone into them over the decades. The developers behind these massive, feature-rich OSes have built the very foundations of the modern world. Without their groundbreaking work in memory management, scheduling, and hardware abstraction, projects like this wouldn't even be imaginable.

**27OS** is simply a hobby project. It is my personal, humble attempt to get closer to the metal and learn how things work under the hood. It’s an exploration into building a computerdiddy—just a fun, experimental Unikernel written in Rust to see if I could touch the hardware directly.

## What is 27OS?

It’s a simple, experimental Ring 0 OS that tries out a few fun concepts:

1. **The Shattered Compositor**: Instead of using a complex display server, I wrote a tiny, direct-to-framebuffer renderer just to see if I could draw some cool cyberpunk geometric shapes on the screen.
2. **The Semantic Concept Graph (SCG)**: A fun little experiment trying to replace traditional files and folders with an in-memory graph of "Concepts" and relationships. 
3. **Intent-Aware Scheduler**: A simplified task scheduler that uses explicit intents rather than complex heuristics.
4. **Bitmap Page Allocator**: A straightforward, mathematically strict physical memory allocator built in Rust.

## How to Build and Run It

If you want to play around with this hobby project, you can easily build and run it in an emulator.

### Prerequisites
- `nasm` (for the bootloader)
- `rustup` (with the `x86_64-unknown-none` target)
- `qemu-system-x86_64` (to run the OS safely in a VM)
- `grub-mkrescue` and `xorriso` (to build the bootable ISO)

### Build the ISO
```bash
make build
```
This compiles the Rust microkernel, assembles the Multiboot2 bootloader, and packages them into a bootable ISO (`build/27OS.iso`).

### Boot the OS
```bash
make run-display
```
This launches QEMU and boots the OS. You'll see the custom graphics and the kernel spinning up.

## Final Thoughts
Again, massive respect to Linux and every other major OS out there. 27OS isn't trying to replace anything—it's just a passionate dive into the fascinating world of low-level programming. 

Feel free to read the source, experiment, and have fun with it!

---
*Authored by Ekansh Panda*