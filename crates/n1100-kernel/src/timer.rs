#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClockTime {
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    pub day: u8,
    pub month: u8,
    pub year: u16,
}

impl ClockTime {
    pub const fn default_2003() -> Self {
        Self {
            hour: 12,
            minute: 0,
            second: 0,
            day: 1,
            month: 10,
            year: 2003,
        }
    }

    pub fn advance_seconds(&mut self, mut secs: u32) {
        while secs > 0 {
            secs -= 1;
            self.second += 1;
            if self.second >= 60 {
                self.second = 0;
                self.minute += 1;
                if self.minute >= 60 {
                    self.minute = 0;
                    self.hour += 1;
                    if self.hour >= 24 {
                        self.hour = 0;
                        self.day += 1;
                        if self.day > 30 {
                            self.day = 1;
                            self.month += 1;
                            if self.month > 12 {
                                self.month = 1;
                                self.year += 1;
                            }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stopwatch {
    pub running: bool,
    pub elapsed_ms: u32,
}

impl Stopwatch {
    pub const fn new() -> Self {
        Self {
            running: false,
            elapsed_ms: 0,
        }
    }

    pub fn toggle(&mut self) {
        self.running = !self.running;
    }

    pub fn reset(&mut self) {
        self.running = false;
        self.elapsed_ms = 0;
    }
}

pub struct SysTimer {
    pub uptime_ms: u64,
    sub_sec_ms: u32,
    pub clock: ClockTime,
    pub alarm_enabled: bool,
    pub alarm_hour: u8,
    pub alarm_minute: u8,
    pub stopwatch: Stopwatch,
    pub idle_ms: u32,
    pub backlight_on: bool,
    pub screensaver_active: bool,
}

impl SysTimer {
    pub const fn new() -> Self {
        Self {
            uptime_ms: 0,
            sub_sec_ms: 0,
            clock: ClockTime::default_2003(),
            alarm_enabled: false,
            alarm_hour: 7,
            alarm_minute: 0,
            stopwatch: Stopwatch::new(),
            idle_ms: 0,
            backlight_on: true,
            screensaver_active: false,
        }
    }

    pub fn notify_activity(&mut self) {
        self.idle_ms = 0;
        self.backlight_on = true;
        self.screensaver_active = false;
    }

    pub fn tick_ms(&mut self, dt_ms: u32) -> bool {
        self.uptime_ms = self.uptime_ms.saturating_add(dt_ms as u64);
        self.idle_ms = self.idle_ms.saturating_add(dt_ms);
        if self.idle_ms >= 15_000 {
            self.backlight_on = false;
        }
        if self.idle_ms >= 30_000 {
            self.screensaver_active = true;
        }
        if self.stopwatch.running {
            self.stopwatch.elapsed_ms = self.stopwatch.elapsed_ms.saturating_add(dt_ms);
        }

        self.sub_sec_ms += dt_ms;
        let mut alarm_fired = false;
        if self.sub_sec_ms >= 1000 {
            let secs = self.sub_sec_ms / 1000;
            self.sub_sec_ms %= 1000;
            let prev_min = self.clock.minute;
            self.clock.advance_seconds(secs);
            if self.alarm_enabled
                && self.clock.minute != prev_min
                && self.clock.hour == self.alarm_hour
                && self.clock.minute == self.alarm_minute
            {
                alarm_fired = true;
            }
        }
        alarm_fired
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timer_stopwatch_and_screensaver() {
        let mut t = SysTimer::new();
        t.stopwatch.toggle();
        t.tick_ms(30_000);
        assert_eq!(t.stopwatch.elapsed_ms, 30_000);
        assert!(!t.backlight_on);
        assert!(t.screensaver_active);
    }
}
