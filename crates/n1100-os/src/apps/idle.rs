use crate::ui::CONTENT_Y;
use n1100_drivers::gsm::GsmBand;
use n1100_drivers::mono_lcd::{FontScale, MonoFramebuffer};
use n1100_kernel::timer::ClockTime;

pub fn render_idle(
    fb: &mut MonoFramebuffer,
    clock: ClockTime,
    band: GsmBand,
    font_scale: FontScale,
    screensaver: bool,
    tick_count: u32,
) {
    if screensaver {
        fb.clear(false);
        let x = ((tick_count * 2) % 60) as i32;
        fb.draw_str(x, 26, "NOKIA", true, FontScale::Normal);
        return;
    }

    fb.draw_str(6, CONTENT_Y + 2, band.label(), true, FontScale::Normal);

    let mut tbuf = [b'0'; 5];
    tbuf[0] = b'0' + (clock.hour / 10);
    tbuf[1] = b'0' + (clock.hour % 10);
    tbuf[2] = b':';
    tbuf[3] = b'0' + (clock.minute / 10);
    tbuf[4] = b'0' + (clock.minute % 10);
    let tstr = core::str::from_utf8(&tbuf).unwrap_or("12:00");
    fb.draw_str(18, CONTENT_Y + 14, tstr, true, font_scale);

    fb.draw_str(6, CONTENT_Y + 32, "Hold C: Torch", true, FontScale::Normal);
}
