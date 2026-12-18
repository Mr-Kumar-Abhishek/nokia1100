use crate::mmio_map;
use n1100_arch::mmio::WriteOnly;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MonoNote {
    pub freq_hz: u16,
    pub duration_ms: u16,
}

/// Monophonic piezo buzzer + vibration motor driver (no polyphonic synth on Nokia 1100).
pub struct MonoBuzzer {
    pub freq_hz: u16,
    pub remaining_ms: u16,
    pub vibration_on: bool,
    pub volume: u8,
    tone_reg: WriteOnly<u32>,
    vibe_reg: WriteOnly<u32>,
}

impl MonoBuzzer {
    pub const fn new() -> Self {
        Self {
            freq_hz: 0,
            remaining_ms: 0,
            vibration_on: false,
            volume: 5,
            tone_reg: WriteOnly::new(mmio_map::BUZZER_BASE),
            vibe_reg: WriteOnly::new(mmio_map::BUZZER_BASE + 4),
        }
    }

    pub fn play(&mut self, note: MonoNote) {
        self.freq_hz = note.freq_hz;
        self.remaining_ms = note.duration_ms;
    }

    pub fn stop(&mut self) {
        self.freq_hz = 0;
        self.remaining_ms = 0;
    }

    pub fn tick_ms(&mut self, dt_ms: u16) {
        if self.remaining_ms > 0 {
            if self.remaining_ms <= dt_ms {
                self.stop();
            } else {
                self.remaining_ms -= dt_ms;
            }
        }
    }

    pub unsafe fn flush_to_hardware(&self) {
        let packed = if self.remaining_ms > 0 {
            ((self.freq_hz as u32) << 16) | ((self.volume as u32) << 8) | 0x01
        } else {
            0
        };
        unsafe {
            self.tone_reg.write(packed);
            self.vibe_reg.write(u32::from(self.vibration_on));
        }
    }
}

pub const NOKIA_MONO_TUNE: &[MonoNote] = &[
    MonoNote { freq_hz: 659, duration_ms: 120 },
    MonoNote { freq_hz: 587, duration_ms: 120 },
    MonoNote { freq_hz: 370, duration_ms: 240 },
    MonoNote { freq_hz: 415, duration_ms: 240 },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mono_buzzer_plays_and_expires() {
        let mut b = MonoBuzzer::new();
        b.play(NOKIA_MONO_TUNE[0]);
        assert_eq!(b.freq_hz, 659);
        b.tick_ms(120);
        assert_eq!(b.freq_hz, 0);
    }
}
