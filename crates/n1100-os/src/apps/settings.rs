use crate::ui::{CONTENT_Y, LINE_H};
use n1100_drivers::mono_lcd::{FontScale, MonoFramebuffer};
use n1100_drivers::torch::TorchDriver;

pub struct SettingsAppState {
    pub font_scale: FontScale,
}

impl SettingsAppState {
    pub const fn new() -> Self {
        Self {
            font_scale: FontScale::Normal,
        }
    }

    pub fn render(&self, fb: &mut MonoFramebuffer, torch: &TorchDriver) {
        fb.draw_str(4, CONTENT_Y + 1, "1100 Settings", true, FontScale::Normal);
        let t_str = if torch.on { "Torch: ON" } else { "Torch: OFF" };
        fb.draw_str(4, CONTENT_Y + 1 + LINE_H, t_str, true, FontScale::Normal);
        let f_str = match self.font_scale {
            FontScale::Normal => "Font: Normal",
            FontScale::Large => "Font: Large",
        };
        fb.draw_str(4, CONTENT_Y + 1 + 2 * LINE_H, f_str, true, FontScale::Normal);
        fb.draw_str(4, CONTENT_Y + 1 + 3 * LINE_H, "2MB / BL-5C 850", true, FontScale::Normal);
    }
}
