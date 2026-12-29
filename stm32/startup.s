@ =============================================================================
@ Copyright (C) 2026 Sam Peterson
@ Licensed under the GNU General Public License v3.0; see LICENSE.
@
@ Description:
@ Starts a Marlin program on the STM32H723: the vector table, and what has to
@ happen before main.
@ =============================================================================

    .syntax unified
    .thumb

    .section .vectors, "a"
    .word stack_top
    .word reset
    .rept 14            @ the other exceptions, none of which are expected
    .word hang
    .endr

    .text
    .global reset
    .thumb_func
reset:
    @ RAM can't be relied on until the power supply is chosen: the LDO, in PWR_CR3
    ldr r0, =0x58024800
    ldr r1, [r0, #0x0c]
    orr r1, r1, #2
    str r1, [r0, #0x0c]
wait_for_power:
    ldr r1, [r0, #0x04]
    tst r1, #(1 << 13)  @ ACTVOSRDY, in PWR_CSR1
    beq wait_for_power

    @ allow the FPU to be used, in CPACR
    ldr r0, =0xe000ed88
    ldr r1, [r0]
    orr r1, r1, #(0xf << 20)
    str r1, [r0]
    dsb
    isb

    bl main

    .thumb_func
hang:
    b hang
