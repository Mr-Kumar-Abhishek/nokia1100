#[cfg(all(target_arch = "aarch64", not(test)))]
core::arch::global_asm!(
    r#"
.section .text.boot, "ax"
.global _start
.type _start, %function
_start:
    msr daifset, #0xf
    adrp x0, __stack_top
    add  x0, x0, :lo12:__stack_top
    mov  sp, x0

    adrp x0, __data_load
    add  x0, x0, :lo12:__data_load
    adrp x1, __data_start
    add  x1, x1, :lo12:__data_start
    adrp x2, __data_end
    add  x2, x2, :lo12:__data_end
1:
    cmp  x1, x2
    b.hs 2f
    ldr  x3, [x0], #8
    str  x3, [x1], #8
    b    1b
2:

    adrp x1, __bss_start
    add  x1, x1, :lo12:__bss_start
    adrp x2, __bss_end
    add  x2, x2, :lo12:__bss_end
3:
    cmp  x1, x2
    b.hs 4f
    str  xzr, [x1], #8
    b    3b
4:

    adrp x0, _n1100_vectors
    add  x0, x0, :lo12:_n1100_vectors
    msr  vbar_el1, x0
    isb

    bl   kernel_main
5:
    wfi
    b    5b

.section .text.vectors, "ax"
.balign 2048
.global _n1100_vectors
_n1100_vectors:
    .rept 16
    b _n1100_unhandled_exception
    .balign 128
    .endr

_n1100_unhandled_exception:
    wfi
    b _n1100_unhandled_exception
"#
);

#[inline(always)]
pub fn wait_for_interrupt() {
    #[cfg(all(target_arch = "aarch64", not(test)))]
    unsafe {
        core::arch::asm!("wfi", options(nomem, nostack, preserves_flags));
    }
}

#[inline(always)]
pub fn disable_irqs() {
    #[cfg(all(target_arch = "aarch64", not(test)))]
    unsafe {
        core::arch::asm!("msr daifset, #0x2", options(nomem, nostack));
    }
}

#[inline(always)]
pub fn enable_irqs() {
    #[cfg(all(target_arch = "aarch64", not(test)))]
    unsafe {
        core::arch::asm!("msr daifclr, #0x2", options(nomem, nostack));
    }
}
