use crate::mmio_map;
use n1100_arch::mmio::ReadOnly;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Num0,
    Num1,
    Num2,
    Num3,
    Num4,
    Num5,
    Num6,
    Num7,
    Num8,
    Num9,
    Star,
    Hash,
    Navi,
    Clear,
    Up,
    Down,
    Call,
    EndPower,
}

impl Key {
    pub fn as_digit(self) -> Option<u8> {
        match self {
            Key::Num0 => Some(0),
            Key::Num1 => Some(1),
            Key::Num2 => Some(2),
            Key::Num3 => Some(3),
            Key::Num4 => Some(4),
            Key::Num5 => Some(5),
            Key::Num6 => Some(6),
            Key::Num7 => Some(7),
            Key::Num8 => Some(8),
            Key::Num9 => Some(9),
            _ => None,
        }
    }

    pub fn from_scancode(code: u8) -> Option<Self> {
        match code {
            0x00 => Some(Key::Num0),
            0x01 => Some(Key::Num1),
            0x02 => Some(Key::Num2),
            0x03 => Some(Key::Num3),
            0x04 => Some(Key::Num4),
            0x05 => Some(Key::Num5),
            0x06 => Some(Key::Num6),
            0x07 => Some(Key::Num7),
            0x08 => Some(Key::Num8),
            0x09 => Some(Key::Num9),
            0x0A => Some(Key::Star),
            0x0B => Some(Key::Hash),
            0x10 => Some(Key::Navi),
            0x11 => Some(Key::Clear),
            0x12 => Some(Key::Up),
            0x13 => Some(Key::Down),
            0x14 => Some(Key::Call),
            0x15 => Some(Key::EndPower),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyAction {
    Press,
    Release,
    LongPress,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyEvent {
    pub key: Key,
    pub action: KeyAction,
}

pub struct KeypadMatrix {
    status_reg: ReadOnly<u32>,
    scancode_reg: ReadOnly<u32>,
    last_code: Option<u8>,
}

impl KeypadMatrix {
    pub const fn new() -> Self {
        Self {
            status_reg: ReadOnly::new(mmio_map::KEYPAD_BASE),
            scancode_reg: ReadOnly::new(mmio_map::KEYPAD_BASE + 4),
            last_code: None,
        }
    }

    pub unsafe fn poll(&mut self) -> Option<KeyEvent> {
        let st = unsafe { self.status_reg.read() };
        if (st & 0x01) == 0 {
            if let Some(prev) = self.last_code.take() {
                return Key::from_scancode(prev).map(|key| KeyEvent {
                    key,
                    action: KeyAction::Release,
                });
            }
            return None;
        }
        let code = (unsafe { self.scancode_reg.read() } & 0xFF) as u8;
        if self.last_code == Some(code) {
            return None;
        }
        self.last_code = Some(code);
        Key::from_scancode(code).map(|key| KeyEvent {
            key,
            action: KeyAction::Press,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keypad_scancodes_and_digits() {
        assert_eq!(Key::from_scancode(0x10), Some(Key::Navi));
        assert_eq!(Key::from_scancode(0x11), Some(Key::Clear));
        assert_eq!(Key::Num7.as_digit(), Some(7));
        assert_eq!(Key::Star.as_digit(), None);
    }
}
