/// Nokia DCT-4 UPP2M (ARM7TDMI) platform metadata for Nokia 1100.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Upp2mBootInfo {
    pub cpu_name: &'static str,
    pub flash_base: usize,
    pub flash_bytes: usize,
    pub sram_base: usize,
    pub sram_bytes: usize,
}

pub const UPP2M_N1100_INFO: Upp2mBootInfo = Upp2mBootInfo {
    cpu_name: "Nokia DCT-4 UPP2M (ARM7TDMI)",
    flash_base: 0x0100_0000,
    flash_bytes: 2 * 1024 * 1024,
    sram_base: 0x0000_0000,
    sram_bytes: 256 * 1024,
};

#[cfg(all(target_arch = "arm", not(test)))]
core::arch::global_asm!(
    r#"
.section .vectors, "ax"
.global _start
_start:
    b _upp2m_reset
    b _upp2m_undef
    b _upp2m_swi
    b _upp2m_pabort
    b _upp2m_dabort
    nop
    b _upp2m_irq
    b _upp2m_fiq

.section .text.boot, "ax"
_upp2m_reset:
    mrs r0, cpsr
    orr r0, r0, #0xC0
    msr cpsr_c, r0
    ldr sp, =__stack_top
    bl  kernel_main
1:
    b   1b

_upp2m_undef:
_upp2m_swi:
_upp2m_pabort:
_upp2m_dabort:
_upp2m_irq:
_upp2m_fiq:
    b .
"#
);

#[inline(always)]
pub fn wait_for_interrupt() {
    core::hint::spin_loop();
}

#[inline(always)]
pub fn disable_irqs() {
    #[cfg(all(target_arch = "arm", not(test)))]
    unsafe {
        core::arch::asm!(
            "mrs {0}, cpsr",
            "orr {0}, {0}, #0x80",
            "msr cpsr_c, {0}",
            out(reg) _,
            options(nomem, nostack)
        );
    }
}

#[inline(always)]
pub fn enable_irqs() {
    #[cfg(all(target_arch = "arm", not(test)))]
    unsafe {
        core::arch::asm!(
            "mrs {0}, cpsr",
            "bic {0}, {0}, #0x80",
            "msr cpsr_c, {0}",
            out(reg) _,
            options(nomem, nostack)
        );
    }
}
