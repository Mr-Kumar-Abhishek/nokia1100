use crate::mmio_map;
use crate::specs::{BATTERY_CAPACITY_MAH, STANDBY_HOURS_MAX, TALK_MINUTES_MAX};
use n1100_arch::mmio::ReadOnly;

/// Removable BL-5C Li-Ion 850 mAh (3.7V) battery state.
/// Standby: up to 400 h (~2.125 mA). Talk: up to 270 min (~188.9 mA).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatteryBlc5 {
    pub charge_uah: u32,
    pub voltage_mv: u16,
    pub charging: bool,
}

impl BatteryBlc5 {
    pub const MAX_CHARGE_UAH: u32 = BATTERY_CAPACITY_MAH * 1000;

    pub const fn full() -> Self {
        Self {
            charge_uah: Self::MAX_CHARGE_UAH,
            voltage_mv: 4200,
            charging: false,
        }
    }

    pub fn percent(&self) -> u8 {
        ((self.charge_uah as u64 * 100) / Self::MAX_CHARGE_UAH as u64).min(100) as u8
    }

    pub fn bars(&self) -> u8 {
        match self.percent() {
            0..=10 => 0,
            11..=35 => 1,
            36..=65 => 2,
            66..=85 => 3,
            _ => 4,
        }
    }

    pub fn standby_hours_remaining(&self) -> u32 {
        (self.charge_uah as u64 * STANDBY_HOURS_MAX as u64 / Self::MAX_CHARGE_UAH as u64) as u32
    }

    pub fn talk_minutes_remaining(&self) -> u32 {
        (self.charge_uah as u64 * TALK_MINUTES_MAX as u64 / Self::MAX_CHARGE_UAH as u64) as u32
    }

    pub fn tick_ms(&mut self, dt_ms: u32, in_call: bool, backlight_on: bool, torch_on: bool) {
        if self.charging {
            let gain = (350_000u64 * dt_ms as u64) / 3_600_000;
            self.charge_uah = (self.charge_uah + gain.max(1) as u32).min(Self::MAX_CHARGE_UAH);
        } else {
            // Base standby ~2,125 uA (850,000 / 400h)
            let mut draw_ua: u64 = 2_125;
            if backlight_on {
                draw_ua += 8_000;
            }
            if torch_on {
                draw_ua += 60_000;
            }
            if in_call {
                // ~188,889 uA (850,000 / 4.5h)
                draw_ua = 188_889 + if torch_on { 60_000 } else { 0 };
            }
            let drain = (draw_ua * dt_ms as u64) / 3_600_000;
            self.charge_uah = self.charge_uah.saturating_sub(drain as u32);
        }
        let pct = self.percent() as u16;
        self.voltage_mv = 3300 + (pct * 9);
    }
}

pub struct PmuDriver {
    charge_reg: ReadOnly<u32>,
}

impl PmuDriver {
    pub const fn new() -> Self {
        Self {
            charge_reg: ReadOnly::new(mmio_map::PMU_BASE + 4),
        }
    }

    pub unsafe fn is_charging(&self) -> bool {
        (unsafe { self.charge_reg.read() } & 0x01) != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blc5_850mah_400h_standby_and_270m_talk() {
        let mut b = BatteryBlc5::full();
        assert_eq!(b.standby_hours_remaining(), 400);
        assert_eq!(b.talk_minutes_remaining(), 270);
        // 135 minutes (half of 4h30m) talk should consume ~50%
        b.tick_ms(135 * 60 * 1000, true, false, false);
        assert!((49..=51).contains(&b.percent()));
    }
}
