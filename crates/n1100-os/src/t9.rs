/// T9 predictive text engine + multi-tap fallback for Nokia 1100 SMS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    T9,
    MultiTap,
    Numeric,
}

pub struct T9Engine {
    pub mode: InputMode,
    digits: [u8; 16],
    len: usize,
    match_idx: usize,
}

impl T9Engine {
    pub const fn new() -> Self {
        Self {
            mode: InputMode::T9,
            digits: [0; 16],
            len: 0,
            match_idx: 0,
        }
    }

    pub fn clear(&mut self) {
        self.len = 0;
        self.match_idx = 0;
    }

    pub fn push_digit(&mut self, digit: u8) -> Option<&'static str> {
        if !(2..=9).contains(&digit) {
            return None;
        }
        if self.len < self.digits.len() {
            self.digits[self.len] = digit;
            self.len += 1;
            self.match_idx = 0;
        }
        self.current_word()
    }

    pub fn current_word(&self) -> Option<&'static str> {
        if self.len == 0 {
            return None;
        }
        let target = &self.digits[..self.len];
        let mut seen = 0usize;
        for &w in T9_DICT {
            if w.len() >= target.len() && matches_prefix(w, target) {
                if seen == self.match_idx {
                    return Some(w);
                }
                seen += 1;
            }
        }
        None
    }
}

const fn char_to_digit(ch: u8) -> u8 {
    match ch.to_ascii_lowercase() {
        b'a'..=b'c' => 2,
        b'd'..=b'f' => 3,
        b'g'..=b'i' => 4,
        b'j'..=b'l' => 5,
        b'm'..=b'o' => 6,
        b'p'..=b's' => 7,
        b't'..=b'v' => 8,
        b'w'..=b'z' => 9,
        _ => 0,
    }
}

fn matches_prefix(word: &str, digits: &[u8]) -> bool {
    for (b, &d) in word.as_bytes().iter().zip(digits.iter()) {
        if char_to_digit(*b) != d {
            return false;
        }
    }
    true
}

const T9_DICT: &[&str] = &[
    "nokia", "hello", "call", "home", "work", "good", "yes", "no", "ok", "thanks",
    "please", "meet", "soon", "today", "tomorrow", "where", "sorry", "wait", "here",
    "snake", "torch", "light", "sms", "time", "alarm",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t9_predicts_nokia_and_torch() {
        let mut t9 = T9Engine::new();
        for &d in &[6, 6, 5, 4, 2] {
            t9.push_digit(d);
        }
        assert_eq!(t9.current_word(), Some("nokia"));
        t9.clear();
        for &d in &[8, 6, 7, 2, 4] {
            t9.push_digit(d);
        }
        assert_eq!(t9.current_word(), Some("torch"));
    }
}
