use crate::ui::CONTENT_Y;
use n1100_drivers::buzzer::{MonoBuzzer, MonoNote, NOKIA_MONO_TUNE};
use n1100_drivers::mono_lcd::{FontScale, MonoFramebuffer};

/// Built-in monophonic ringtone composer.
pub struct ComposerState {
    pub notes: [MonoNote; 8],
    pub len: usize,
    pub cursor: usize,
}

impl ComposerState {
    pub const fn new() -> Self {
        Self {
            notes: [MonoNote {
                freq_hz: 523,
                duration_ms: 150,
            }; 8],
            len: 4,
            cursor: 0,
        }
    }

    pub fn play_preview(&self, buzzer: &mut MonoBuzzer) {
        buzzer.play(NOKIA_MONO_TUNE[0]);
    }

    pub fn render(&self, fb: &mut MonoFramebuffer) {
        fb.draw_str(4, CONTENT_Y + 2, "Mono Composer", true, FontScale::Normal);
        fb.draw_str(4, CONTENT_Y + 15, "4c 5d 6e 7f", true, FontScale::Normal);
        fb.draw_str(4, CONTENT_Y + 28, "Navi: Preview", true, FontScale::Normal);
    }
}
