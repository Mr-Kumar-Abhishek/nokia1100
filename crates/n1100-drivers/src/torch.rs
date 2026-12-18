use crate::mmio_map;
use n1100_arch::mmio::WriteOnly;

/// Top-edge white LED Flashlight (Torch) driver on the Nokia 1100.
pub struct TorchDriver {
    gpio_reg: WriteOnly<u32>,
    pub on: bool,
}

impl TorchDriver {
    pub const fn new() -> Self {
        Self {
            gpio_reg: WriteOnly::new(mmio_map::TORCH_BASE),
            on: false,
        }
    }

    pub fn set_on(&mut self, on: bool) {
        self.on = on;
    }

    pub fn toggle(&mut self) -> bool {
        self.on = !self.on;
        self.on
    }

    pub unsafe fn flush_to_hardware(&self) {
        unsafe { self.gpio_reg.write(u32::from(self.on)) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn torch_toggles_state() {
        let mut t = TorchDriver::new();
        assert!(!t.on);
        assert!(t.toggle());
        assert!(t.on);
        t.set_on(false);
        assert!(!t.on);
    }
}
