use crate::mmio_map;
use n1100_arch::mmio::{ReadOnly, ReadWrite, WriteOnly};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GsmBand {
    Gsm900_1800,
    Gsm850_1900,
}

impl GsmBand {
    pub const fn label(self) -> &'static str {
        match self {
            GsmBand::Gsm900_1800 => "GSM 900/1800",
            GsmBand::Gsm850_1900 => "GSM 850/1900",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimState {
    Absent,
    PinLocked,
    Ready,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallState {
    Idle,
    Dialing,
    Ringing,
    Active,
}

/// 2G GSM voice/SMS baseband driver (no GPRS on Nokia 1100).
pub struct GsmModem {
    uart_tx: WriteOnly<u32>,
    uart_rx: ReadOnly<u32>,
    uart_status: ReadOnly<u32>,
    sim_status: ReadOnly<u32>,
    band_ctrl: ReadWrite<u32>,
    pub band: GsmBand,
    pub sim: SimState,
    pub call_state: CallState,
    pub signal_bars: u8,
}

impl GsmModem {
    pub const fn new() -> Self {
        Self {
            uart_tx: WriteOnly::new(mmio_map::GSM_UART_BASE),
            uart_rx: ReadOnly::new(mmio_map::GSM_UART_BASE + 4),
            uart_status: ReadOnly::new(mmio_map::GSM_UART_BASE + 8),
            sim_status: ReadOnly::new(mmio_map::SIM_BASE),
            band_ctrl: ReadWrite::new(mmio_map::GSM_UART_BASE + 12),
            band: GsmBand::Gsm900_1800,
            sim: SimState::Ready,
            call_state: CallState::Idle,
            signal_bars: 4,
        }
    }

    pub unsafe fn init(&mut self, band: GsmBand) {
        self.band = band;
        let val = match band {
            GsmBand::Gsm900_1800 => 0x01,
            GsmBand::Gsm850_1900 => 0x02,
        };
        unsafe { self.band_ctrl.write(val) };
    }

    pub unsafe fn read_sim_hardware(&mut self) -> SimState {
        let st = unsafe { self.sim_status.read() } & 0x03;
        self.sim = match st {
            0 => SimState::Absent,
            1 => SimState::PinLocked,
            _ => SimState::Ready,
        };
        self.sim
    }

    pub unsafe fn send_byte(&self, b: u8) {
        unsafe { self.uart_tx.write(b as u32) };
    }

    pub unsafe fn recv_byte(&self) -> Option<u8> {
        if (unsafe { self.uart_status.read() } & 0x01) != 0 {
            Some((unsafe { self.uart_rx.read() } & 0xFF) as u8)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gsm_band_labels() {
        assert_eq!(GsmBand::Gsm900_1800.label(), "GSM 900/1800");
        assert_eq!(GsmBand::Gsm850_1900.label(), "GSM 850/1900");
    }
}
