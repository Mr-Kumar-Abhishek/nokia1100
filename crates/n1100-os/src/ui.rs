use n1100_drivers::mono_lcd::{FontScale, MonoFramebuffer};
use n1100_drivers::specs::{DISPLAY_HEIGHT, DISPLAY_WIDTH};

pub const STATUS_H: i32 = 10;
pub const CONTENT_Y: i32 = 11;
pub const SOFTKEY_Y: i32 = 55;
pub const LINE_H: i32 = 11;

pub struct StatusBar {
    pub signal_bars: u8,
    pub torch_on: bool,
    pub unread_sms: bool,
    pub battery_bars: u8,
}

pub fn draw_chrome(fb: &mut MonoFramebuffer, st: StatusBar, navi_label: &str) {
    fb.clear(false);

    // Signal bars (left)
    for b in 0..4 {
        let h = 2 + b as i32 * 2;
        if b < st.signal_bars {
            fb.fill_rect(2 + b as i32 * 3, 9 - h, 2, h, true);
        }
    }

    if st.torch_on {
        fb.draw_str(18, 1, "TORCH", true, FontScale::Normal);
    } else if st.unread_sms {
        fb.draw_str(18, 1, "SMS", true, FontScale::Normal);
    }

    // Battery icon (right)
    fb.draw_rect(76, 2, 16, 6, true);
    fb.fill_rect(92, 4, 2, 2, true);
    for b in 0..4 {
        if b < st.battery_bars {
            fb.fill_rect(78 + b as i32 * 3, 3, 2, 4, true);
        }
    }

    fb.draw_hline(0, STATUS_H, DISPLAY_WIDTH as i32, true);
    fb.draw_hline(0, SOFTKEY_Y, DISPLAY_WIDTH as i32, true);
    let nx = ((DISPLAY_WIDTH as i32) - (navi_label.len() as i32) * 6) / 2;
    fb.draw_str(
        nx.max(2),
        (DISPLAY_HEIGHT as i32) - 8,
        navi_label,
        true,
        FontScale::Normal,
    );
}
