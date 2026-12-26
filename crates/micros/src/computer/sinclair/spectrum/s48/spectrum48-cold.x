/* A 48K image with read-only assets below the executable code. */
ENTRY(__boot)

MEMORY
{
    RAM (rwx) : ORIGIN = 0x7400, LENGTH = 0x8c00
}

SECTIONS
{
    .boot :
    {
        /* BASIC enters here. JP _start takes the runtime out of contended RAM. */
        __boot = .;
        BYTE(0xc3)
        SHORT(_start)
    } > RAM

    .cold :
    {
        *(.rodata.spectrum_cold .rodata.spectrum_cold.*)
    } > RAM

    .rodata :
    {
        *(.rodata .rodata.*)
    } > RAM

    .text MAX(0x8000, .) :
    {
        KEEP(*(.text._start))
        *(.text .text.*)
    } > RAM

    .data :
    {
        *(.data .data.*)
    } > RAM

    .bss (NOLOAD) :
    {
        __bss_start = .;
        *(.bss .bss.*)
        *(COMMON)
        __bss_end = .;
    } > RAM

    /* The startup loop uses a 16-bit exclusive end address. */
    ASSERT(__bss_end < 0x10000, "Spectrum BSS end must fit a 16-bit pointer")

    /DISCARD/ :
    {
        *(.eh_frame*)
        *(.comment*)
    }
}
