use crate::ui::{CONTENT_Y, LINE_H};
use n1100_drivers::keypad::Key;
use n1100_drivers::mono_lcd::{FontScale, MonoFramebuffer};

/// Built-in Nokia 1100 games: Snake II and Space Impact+.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameKind {
    Menu,
    SnakeII,
    SpaceImpactPlus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    Right,
    Left,
    Up,
    Down,
}

pub struct GamesAppState {
    pub active: GameKind,
    pub menu_cursor: usize,
    // Snake II
    pub snake_x: [i32; 16],
    pub snake_y: [i32; 16],
    pub snake_len: usize,
    pub snake_dir: Dir,
    pub food_x: i32,
    pub food_y: i32,
    pub snake_score: u16,
    // Space Impact+
    pub ship_y: i32,
    pub shot_x: Option<i32>,
    pub shot_y: i32,
    pub alien_x: i32,
    pub alien_y: i32,
    pub space_score: u16,
}

impl GamesAppState {
    pub const fn new() -> Self {
        Self {
            active: GameKind::Menu,
            menu_cursor: 0,
            snake_x: [48, 46, 44, 42, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            snake_y: [32; 16],
            snake_len: 4,
            snake_dir: Dir::Right,
            food_x: 64,
            food_y: 32,
            snake_score: 0,
            ship_y: 30,
            shot_x: None,
            shot_y: 30,
            alien_x: 84,
            alien_y: 30,
            space_score: 0,
        }
    }

    pub fn on_key(&mut self, key: Key) {
        match self.active {
            GameKind::Menu => match key {
                Key::Up | Key::Down => self.menu_cursor = 1 - self.menu_cursor,
                Key::Navi => {
                    self.active = if self.menu_cursor == 0 {
                        GameKind::SnakeII
                    } else {
                        GameKind::SpaceImpactPlus
                    };
                }
                _ => {}
            },
            GameKind::SnakeII => match key {
                Key::Num2 | Key::Up => self.snake_dir = Dir::Up,
                Key::Num8 | Key::Down => self.snake_dir = Dir::Down,
                Key::Num4 => self.snake_dir = Dir::Left,
                Key::Num6 => self.snake_dir = Dir::Right,
                Key::Clear => self.active = GameKind::Menu,
                _ => {}
            },
            GameKind::SpaceImpactPlus => match key {
                Key::Up | Key::Num2 => self.ship_y = (self.ship_y - 4).max(14),
                Key::Down | Key::Num8 => self.ship_y = (self.ship_y + 4).min(48),
                Key::Navi | Key::Num5 => {
                    if self.shot_x.is_none() {
                        self.shot_x = Some(14);
                        self.shot_y = self.ship_y + 2;
                    }
                }
                Key::Clear => self.active = GameKind::Menu,
                _ => {}
            },
        }
    }

    pub fn tick(&mut self) {
        match self.active {
            GameKind::SnakeII => {
                for i in (1..self.snake_len).rev() {
                    self.snake_x[i] = self.snake_x[i - 1];
                    self.snake_y[i] = self.snake_y[i - 1];
                }
                match self.snake_dir {
                    Dir::Right => self.snake_x[0] = (self.snake_x[0] + 2).min(92),
                    Dir::Left => self.snake_x[0] = (self.snake_x[0] - 2).max(2),
                    Dir::Up => self.snake_y[0] = (self.snake_y[0] - 2).max(12),
                    Dir::Down => self.snake_y[0] = (self.snake_y[0] + 2).min(52),
                }
                if (self.snake_x[0] - self.food_x).abs() <= 2
                    && (self.snake_y[0] - self.food_y).abs() <= 2
                {
                    self.snake_score = self.snake_score.saturating_add(5);
                    if self.snake_len < self.snake_x.len() {
                        self.snake_len += 1;
                    }
                    self.food_x = 16 + ((self.snake_score as i32 * 7) % 70);
                }
            }
            GameKind::SpaceImpactPlus => {
                self.alien_x -= 1;
                if let Some(sx) = self.shot_x {
                    if sx >= self.alien_x && (self.shot_y - self.alien_y).abs() <= 4 {
                        self.space_score = self.space_score.saturating_add(10);
                        self.shot_x = None;
                        self.alien_x = 88;
                        self.alien_y = 16 + ((self.space_score as i32 * 3) % 30);
                    } else if sx >= 94 {
                        self.shot_x = None;
                    } else {
                        self.shot_x = Some(sx + 5);
                    }
                }
                if self.alien_x <= 6 {
                    self.alien_x = 88;
                }
            }
            GameKind::Menu => {}
        }
    }

    pub fn render(&self, fb: &mut MonoFramebuffer) {
        match self.active {
            GameKind::Menu => {
                fb.draw_str(4, CONTENT_Y + 2, "Games", true, FontScale::Normal);
                let items = ["1. Snake II", "2. SpaceImpact+"];
                for (i, label) in items.iter().enumerate() {
                    let y = CONTENT_Y + 14 + (i as i32) * LINE_H;
                    if i == self.menu_cursor {
                        fb.fill_rect(2, y - 1, 92, LINE_H, true);
                        fb.draw_str(4, y, label, false, FontScale::Normal);
                    } else {
                        fb.draw_str(4, y, label, true, FontScale::Normal);
                    }
                }
            }
            GameKind::SnakeII => {
                for i in 0..self.snake_len {
                    fb.fill_rect(self.snake_x[i], self.snake_y[i], 2, 2, true);
                }
                fb.fill_rect(self.food_x, self.food_y, 2, 2, true);
            }
            GameKind::SpaceImpactPlus => {
                fb.fill_rect(6, self.ship_y, 6, 4, true);
                if let Some(sx) = self.shot_x {
                    fb.draw_hline(sx, self.shot_y, 3, true);
                }
                fb.fill_rect(self.alien_x, self.alien_y, 5, 5, true);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snake_ii_and_space_impact_plus_work() {
        let mut g = GamesAppState::new();
        g.on_key(Key::Navi);
        assert_eq!(g.active, GameKind::SnakeII);
        let x0 = g.snake_x[0];
        g.tick();
        assert_eq!(g.snake_x[0], x0 + 2);
        g.on_key(Key::Clear);
        assert_eq!(g.active, GameKind::Menu);

        g.on_key(Key::Down);
        g.on_key(Key::Navi);
        assert_eq!(g.active, GameKind::SpaceImpactPlus);
        g.on_key(Key::Navi);
        assert!(g.shot_x.is_some());
    }
}
