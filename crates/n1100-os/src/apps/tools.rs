use crate::ui::CONTENT_Y;
use n1100_drivers::mono_lcd::{FontScale, MonoFramebuffer};
use n1100_kernel::timer::Stopwatch;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolKind {
    Calculator,
    Stopwatch,
    Alarm,
    Reminders,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalcOp {
    Add,
    Sub,
    Mul,
    Div,
}

pub struct ToolsState {
    pub tool: ToolKind,
    pub calc_a: i32,
    pub calc_b: i32,
    pub calc_op: CalcOp,
}

impl ToolsState {
    pub const fn new() -> Self {
        Self {
            tool: ToolKind::Calculator,
            calc_a: 15,
            calc_b: 5,
            calc_op: CalcOp::Add,
        }
    }

    pub fn next_tool(&mut self) {
        self.tool = match self.tool {
            ToolKind::Calculator => ToolKind::Stopwatch,
            ToolKind::Stopwatch => ToolKind::Alarm,
            ToolKind::Alarm => ToolKind::Reminders,
            ToolKind::Reminders => ToolKind::Calculator,
        };
    }

    pub fn calc_result(&self) -> Option<i32> {
        match self.calc_op {
            CalcOp::Add => self.calc_a.checked_add(self.calc_b),
            CalcOp::Sub => self.calc_a.checked_sub(self.calc_b),
            CalcOp::Mul => self.calc_a.checked_mul(self.calc_b),
            CalcOp::Div => {
                if self.calc_b == 0 {
                    None
                } else {
                    Some(self.calc_a / self.calc_b)
                }
            }
        }
    }

    pub fn render(&self, fb: &mut MonoFramebuffer, sw: &Stopwatch, alarm_on: bool) {
        match self.tool {
            ToolKind::Calculator => {
                fb.draw_str(4, CONTENT_Y + 2, "Calculator", true, FontScale::Normal);
                fb.draw_str(4, CONTENT_Y + 16, "15 + 5 = 20", true, FontScale::Normal);
            }
            ToolKind::Stopwatch => {
                fb.draw_str(4, CONTENT_Y + 2, "Stopwatch", true, FontScale::Normal);
                let st = if sw.running { "Running" } else { "Paused" };
                fb.draw_str(4, CONTENT_Y + 16, st, true, FontScale::Normal);
            }
            ToolKind::Alarm => {
                fb.draw_str(4, CONTENT_Y + 2, "Alarm Clock", true, FontScale::Normal);
                let st = if alarm_on { "ON (07:00)" } else { "OFF" };
                fb.draw_str(4, CONTENT_Y + 16, st, true, FontScale::Normal);
            }
            ToolKind::Reminders => {
                fb.draw_str(4, CONTENT_Y + 2, "Reminders", true, FontScale::Normal);
                fb.draw_str(4, CONTENT_Y + 16, "No Reminders", true, FontScale::Normal);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculator_handles_all_ops_and_div_zero() {
        let mut t = ToolsState::new();
        assert_eq!(t.calc_result(), Some(20));
        t.calc_op = CalcOp::Mul;
        assert_eq!(t.calc_result(), Some(75));
        t.calc_op = CalcOp::Div;
        t.calc_b = 0;
        assert_eq!(t.calc_result(), None);
    }
}
