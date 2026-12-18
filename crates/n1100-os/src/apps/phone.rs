use crate::ui::{CONTENT_Y, LINE_H};
use n1100_drivers::gsm::CallState;
use n1100_drivers::mono_lcd::{FontScale, MonoFramebuffer};
use n1100_kernel::s30fs::S30Fs;

pub struct PhoneAppState {
    pub dial_buf: [u8; 16],
    pub dial_len: usize,
    pub tab: u8, // 0=Dial, 1=Dialed(10), 2=Received(10), 3=Missed(10)
}

impl PhoneAppState {
    pub const fn new() -> Self {
        Self {
            dial_buf: [0; 16],
            dial_len: 0,
            tab: 0,
        }
    }

    pub fn push_char(&mut self, ch: u8) {
        if self.dial_len < self.dial_buf.len() {
            self.dial_buf[self.dial_len] = ch;
            self.dial_len += 1;
        }
    }

    pub fn backspace(&mut self) {
        if self.dial_len > 0 {
            self.dial_len -= 1;
        }
    }

    pub fn number_str(&self) -> &str {
        core::str::from_utf8(&self.dial_buf[..self.dial_len]).unwrap_or("")
    }

    pub fn render(&self, fb: &mut MonoFramebuffer, call: CallState, fs: &S30Fs) {
        if call == CallState::Active || call == CallState::Dialing {
            fb.draw_str(4, CONTENT_Y + 4, "Calling...", true, FontScale::Normal);
            fb.draw_str(4, CONTENT_Y + 18, self.number_str(), true, FontScale::Normal);
            return;
        }
        match self.tab {
            0 => {
                fb.draw_str(4, CONTENT_Y + 2, "Number:", true, FontScale::Normal);
                fb.draw_rect(3, CONTENT_Y + 14, 90, 14, true);
                fb.draw_str(6, CONTENT_Y + 17, self.number_str(), true, FontScale::Normal);
            }
            1 => {
                fb.draw_str(4, CONTENT_Y + 2, "Dialed (10)", true, FontScale::Normal);
                for i in 0..3 {
                    if fs.dialed[i].used {
                        fb.draw_str(4, CONTENT_Y + 13 + (i as i32) * LINE_H, fs.dialed[i].number_str(), true, FontScale::Normal);
                    }
                }
            }
            2 => {
                fb.draw_str(4, CONTENT_Y + 2, "Received (10)", true, FontScale::Normal);
                for i in 0..3 {
                    if fs.received[i].used {
                        fb.draw_str(4, CONTENT_Y + 13 + (i as i32) * LINE_H, fs.received[i].number_str(), true, FontScale::Normal);
                    }
                }
            }
            _ => {
                fb.draw_str(4, CONTENT_Y + 2, "Missed (10)", true, FontScale::Normal);
                for i in 0..3 {
                    if fs.missed[i].used {
                        fb.draw_str(4, CONTENT_Y + 13 + (i as i32) * LINE_H, fs.missed[i].number_str(), true, FontScale::Normal);
                    }
                }
            }
        }
    }
}
