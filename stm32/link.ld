/* Memory of the STM32H723ZG. Everything is in flash except the stack, which is in DTCM. */
ENTRY(reset)

MEMORY
{
    FLASH (rx) : ORIGIN = 0x08000000, LENGTH = 1024K
    RAM (rw) : ORIGIN = 0x20000000, LENGTH = 128K
}

stack_top = ORIGIN(RAM) + LENGTH(RAM);

SECTIONS
{
    .text :
    {
        KEEP(*(.vectors))
        *(.text*)
        *(.rodata*)
    } > FLASH

    /* only needed to unwind the stack, which nothing does */
    /DISCARD/ : { *(.ARM.exidx*) }

    /* Marlin has no global variables, and startup.s does not set any up */
    .data : { *(.data*) *(.bss*) *(COMMON) } > RAM
    ASSERT(SIZEOF(.data) == 0, "startup.s does not initialize global variables")
}
