/* 27OS Linker Script */

ENTRY(loader)

SECTIONS
{
    . = 0x100000;

    .boot :
    {
        *(.multiboot)
        *(.boot)
    }

    .text :
    {
        *(.text)
    }

    .rodata :
    {
        *(.rodata)
    }

    .data :
    {
        *(.data)
    }

    .bss :
    {
        *(COMMON)
        *(.bss)
    }
}
