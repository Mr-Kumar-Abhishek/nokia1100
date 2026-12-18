use crate::t9::T9Engine;
use crate::ui::{CONTENT_Y, LINE_H};
use n1100_drivers::mono_lcd::{FontScale, MonoFramebuffer};
use n1100_kernel::s30fs::{S30Fs, SMS_BODY_MAX};

pub const SMS_TEMPLATES: &[&str] = &["Call me back", "Running late", "On my way"];

pub struct MessagingAppState {
    pub composing: bool,
    pub cursor: usize,
    pub draft: [u8; SMS_BODY_MAX],
    pub draft_len: usize,
}

impl MessagingAppState {
    pub const fn new() -> Self {
        Self {
            composing: false,
            cursor: 0,
            draft: [0; SMS_BODY_MAX],
            draft_len: 0,
        }
    }

    pub fn append_word(&mut self, word: &str) {
        for &b in word.as_bytes() {
            if self.draft_len < self.draft.len() {
                self.draft[self.draft_len] = b;
                self.draft_len += 1;
            }
        }
        if self.draft_len < self.draft.len() {
            self.draft[self.draft_len] = b' ';
            self.draft_len += 1;
        }
    }

    pub fn draft_str(&self) -> &str {
        core::str::from_utf8(&self.draft[..self.draft_len]).unwrap_or("")
    }

    pub fn render(&self, fb: &mut MonoFramebuffer, fs: &S30Fs, t9: &T9Engine) {
        if self.composing {
            fb.draw_str(4, CONTENT_Y + 1, "Write SMS (T9)", true, FontScale::Normal);
            fb.draw_str(4, CONTENT_Y + 13, self.draft_str(), true, FontScale::Normal);
            if let Some(w) = t9.current_word() {
                fb.draw_str(4, CONTENT_Y + 30, w, true, FontScale::Normal);
            }
            return;
        }
        fb.draw_str(4, CONTENT_Y + 1, "Messages (50)", true, FontScale::Normal);
        let mut row = 0usize;
        for m in &fs.messages {
            if m.used && row < 3 {
                let y = CONTENT_Y + 12 + (row as i32) * LINE_H;
                if row == self.cursor {
                    fb.fill_rect(2, y - 1, 92, LINE_H, true);
                    fb.draw_str(4, y, m.peer_str(), false, FontScale::Normal);
                } else {
                    fb.draw_str(4, y, m.peer_str(), true, FontScale::Normal);
                }
                row += 1;
            }
        }
    }
}
