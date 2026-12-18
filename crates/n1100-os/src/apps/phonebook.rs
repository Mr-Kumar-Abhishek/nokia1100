use crate::ui::{CONTENT_Y, LINE_H};
use n1100_drivers::mono_lcd::{FontScale, MonoFramebuffer};
use n1100_kernel::s30fs::S30Fs;

pub struct PhonebookAppState {
    pub cursor: usize,
    pub scroll: usize,
}

impl PhonebookAppState {
    pub const fn new() -> Self {
        Self {
            cursor: 0,
            scroll: 0,
        }
    }

    pub fn move_up(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
            if self.cursor < self.scroll {
                self.scroll = self.cursor;
            }
        }
    }

    pub fn move_down(&mut self, count: usize) {
        if self.cursor + 1 < count {
            self.cursor += 1;
            if self.cursor >= self.scroll + 3 {
                self.scroll = self.cursor - 2;
            }
        }
    }

    pub fn render(&self, fb: &mut MonoFramebuffer, fs: &S30Fs) {
        fb.draw_str(4, CONTENT_Y + 1, "Phonebook (50)", true, FontScale::Normal);
        let mut shown = 0usize;
        let mut idx = 0usize;
        for c in &fs.contacts {
            if !c.used {
                continue;
            }
            if idx >= self.scroll && shown < 3 {
                let y = CONTENT_Y + 12 + (shown as i32) * LINE_H;
                if idx == self.cursor {
                    fb.fill_rect(2, y - 1, 92, LINE_H, true);
                    fb.draw_str(4, y, c.name_str(), false, FontScale::Normal);
                } else {
                    fb.draw_str(4, y, c.name_str(), true, FontScale::Normal);
                }
                shown += 1;
            }
            idx += 1;
        }
    }
}
