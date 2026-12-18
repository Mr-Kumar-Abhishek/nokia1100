use n1100_drivers::specs::INTERNAL_FLASH_BYTES;

pub const SRAM_BUDGET_BYTES: usize = 256 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryBudget {
    pub flash_total: usize,
    pub flash_used: usize,
    pub sram_total: usize,
    pub sram_used: usize,
}

impl MemoryBudget {
    pub const fn new(flash_used: usize, sram_used: usize) -> Self {
        Self {
            flash_total: INTERNAL_FLASH_BYTES,
            flash_used,
            sram_total: SRAM_BUDGET_BYTES,
            sram_used,
        }
    }

    pub fn flash_free(&self) -> usize {
        self.flash_total.saturating_sub(self.flash_used)
    }

    pub fn sram_free(&self) -> usize {
        self.sram_total.saturating_sub(self.sram_used)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_budget_2mb_flash_256kb_sram() {
        let b = MemoryBudget::new(512 * 1024, 32 * 1024);
        assert_eq!(b.flash_free(), 1536 * 1024);
        assert_eq!(b.sram_free(), 224 * 1024);
    }
}
