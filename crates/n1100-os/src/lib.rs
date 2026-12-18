#![cfg_attr(not(test), no_std)]

pub mod apps;
pub mod t9;
pub mod ui;

use crate::apps::composer::ComposerState;
use crate::apps::games::GamesAppState;
use crate::apps::idle::render_idle;
use crate::apps::messaging::MessagingAppState;
use crate::apps::phone::PhoneAppState;
use crate::apps::phonebook::PhonebookAppState;
use crate::apps::settings::SettingsAppState;
use crate::apps::tools::ToolsState;
use crate::apps::{AppId, MENU_ITEMS};
use crate::t9::T9Engine;
use crate::ui::{draw_chrome, StatusBar, CONTENT_Y, LINE_H};

use n1100_drivers::buzzer::{MonoBuzzer, NOKIA_MONO_TUNE};
use n1100_drivers::gsm::{CallState, GsmModem};
use n1100_drivers::keypad::{Key, KeyAction};
use n1100_drivers::mono_lcd::{FontScale, MonoFramebuffer};
use n1100_drivers::pmu::BatteryBlc5;
use n1100_drivers::torch::TorchDriver;
use n1100_kernel::irq::{EventQueue, KernelEvent};
use n1100_kernel::s30fs::{CallRecord, Contact, S30Fs, SmsMessage};
use n1100_kernel::task::{Priority, Scheduler};
use n1100_kernel::timer::SysTimer;

pub struct N1100Os {
    pub fb: MonoFramebuffer,
    pub scheduler: Scheduler,
    pub events: EventQueue<32>,
    pub timer: SysTimer,
    pub fs: S30Fs,
    pub modem: GsmModem,
    pub battery: BatteryBlc5,
    pub buzzer: MonoBuzzer,
    pub torch: TorchDriver,
    pub t9: T9Engine,
    pub active_app: AppId,
    pub menu_cursor: usize,
    pub menu_scroll: usize,
    pub tick_counter: u32,
    pub phone: PhoneAppState,
    pub phonebook: PhonebookAppState,
    pub messaging: MessagingAppState,
    pub games: GamesAppState,
    pub composer: ComposerState,
    pub tools: ToolsState,
    pub settings: SettingsAppState,
}

impl N1100Os {
    pub const fn new() -> Self {
        Self {
            fb: MonoFramebuffer::new(),
            scheduler: Scheduler::new(),
            events: EventQueue::new(),
            timer: SysTimer::new(),
            fs: S30Fs::new(),
            modem: GsmModem::new(),
            battery: BatteryBlc5::full(),
            buzzer: MonoBuzzer::new(),
            torch: TorchDriver::new(),
            t9: T9Engine::new(),
            active_app: AppId::Idle,
            menu_cursor: 0,
            menu_scroll: 0,
            tick_counter: 0,
            phone: PhoneAppState::new(),
            phonebook: PhonebookAppState::new(),
            messaging: MessagingAppState::new(),
            games: GamesAppState::new(),
            composer: ComposerState::new(),
            tools: ToolsState::new(),
            settings: SettingsAppState::new(),
        }
    }

    pub fn boot(&mut self) {
        self.scheduler.spawn("gsm_irq", Priority::Critical);
        self.scheduler.spawn("s30_ui", Priority::Normal);
        self.scheduler.spawn("pmu_blc5", Priority::Background);

        if self.fs.contact_count() == 0 {
            let _ = self.fs.add_contact(Contact::new("Voicemail", "121"));
            let _ = self.fs.add_contact(Contact::new("Emergency", "112"));
        }
        let _ = self
            .fs
            .add_sms(SmsMessage::new(true, "Nokia", "Nokia 1100 Ready!"));
        self.buzzer.play(NOKIA_MONO_TUNE[0]);
        self.render();
    }

    pub fn dispatch_event(&mut self, ev: KernelEvent) {
        match ev {
            KernelEvent::Key(ke) if ke.action == KeyAction::LongPress && ke.key == Key::Clear => {
                // Iconic Nokia 1100 shortcut: hold Clear (C) to toggle LED Flashlight
                self.torch.toggle();
            }
            KernelEvent::Key(ke) if ke.action == KeyAction::Press => {
                self.timer.notify_activity();
                self.handle_key(ke.key);
            }
            KernelEvent::Tick(dt_ms) => self.tick_ms(dt_ms),
            KernelEvent::IncomingCall => {
                self.modem.call_state = CallState::Ringing;
                self.active_app = AppId::Phone;
            }
            KernelEvent::IncomingSms => {
                let _ = self.fs.add_sms(SmsMessage::new(true, "555", "Hello!"));
            }
            KernelEvent::AlarmFired => {
                self.buzzer.play(NOKIA_MONO_TUNE[0]);
            }
            _ => {}
        }
    }

    pub fn tick_ms(&mut self, dt_ms: u32) {
        self.tick_counter = self.tick_counter.saturating_add(1);
        self.scheduler.tick(dt_ms as u64);
        self.buzzer.tick_ms(dt_ms as u16);
        if self.timer.tick_ms(dt_ms) {
            let _ = self.events.push(KernelEvent::AlarmFired);
        }
        let in_call = self.modem.call_state == CallState::Active;
        self.battery
            .tick_ms(dt_ms, in_call, self.timer.backlight_on, self.torch.on);
        if self.active_app == AppId::Games {
            self.games.tick();
        }
    }

    fn handle_key(&mut self, key: Key) {
        if key == Key::EndPower {
            if self.modem.call_state != CallState::Idle {
                self.modem.call_state = CallState::Idle;
                self.fs.push_dialed(CallRecord::new(self.phone.number_str(), 10));
            }
            self.active_app = AppId::Idle;
            return;
        }

        match self.active_app {
            AppId::Idle => match key {
                Key::Navi => self.active_app = AppId::MainMenu,
                Key::Down => self.active_app = AppId::Phonebook,
                Key::Call => {
                    self.phone.tab = 1;
                    self.active_app = AppId::Phone;
                }
                k if k.as_digit().is_some() => {
                    if let Some(d) = k.as_digit() {
                        self.phone.dial_len = 0;
                        self.phone.push_char(b'0' + d);
                        self.phone.tab = 0;
                        self.active_app = AppId::Phone;
                    }
                }
                _ => {}
            },
            AppId::MainMenu => match key {
                Key::Up => {
                    if self.menu_cursor > 0 {
                        self.menu_cursor -= 1;
                        if self.menu_cursor < self.menu_scroll {
                            self.menu_scroll = self.menu_cursor;
                        }
                    }
                }
                Key::Down => {
                    if self.menu_cursor + 1 < MENU_ITEMS.len() {
                        self.menu_cursor += 1;
                        if self.menu_cursor >= self.menu_scroll + 3 {
                            self.menu_scroll = self.menu_cursor - 2;
                        }
                    }
                }
                Key::Navi => self.active_app = MENU_ITEMS[self.menu_cursor].1,
                Key::Clear => self.active_app = AppId::Idle,
                _ => {}
            },
            AppId::Messages => match key {
                Key::Navi if !self.messaging.composing => self.messaging.composing = true,
                Key::Navi if self.messaging.composing => {
                    if let Some(w) = self.t9.current_word() {
                        self.messaging.append_word(w);
                        self.t9.clear();
                    }
                }
                k if self.messaging.composing && matches!(k.as_digit(), Some(2..=9)) => {
                    if let Some(d) = k.as_digit() {
                        self.t9.push_digit(d);
                    }
                }
                Key::Clear => {
                    if self.messaging.composing {
                        self.messaging.composing = false;
                    } else {
                        self.active_app = AppId::MainMenu;
                    }
                }
                _ => {}
            },
            AppId::Phone => match key {
                k if k.as_digit().is_some() => {
                    if let Some(d) = k.as_digit() {
                        self.phone.push_char(b'0' + d);
                    }
                }
                Key::Call => {
                    if self.phone.dial_len > 0 {
                        self.modem.call_state = CallState::Active;
                    }
                }
                Key::Up | Key::Down => self.phone.tab = (self.phone.tab + 1) % 4,
                Key::Clear => {
                    if self.phone.dial_len > 0 && self.phone.tab == 0 {
                        self.phone.backspace();
                    } else {
                        self.active_app = AppId::MainMenu;
                    }
                }
                _ => {}
            },
            AppId::Phonebook => match key {
                Key::Up => self.phonebook.move_up(),
                Key::Down => self.phonebook.move_down(self.fs.contact_count()),
                Key::Clear => self.active_app = AppId::MainMenu,
                _ => {}
            },
            AppId::Games => {
                if key == Key::Clear && self.games.active == apps::games::GameKind::Menu {
                    self.active_app = AppId::MainMenu;
                } else {
                    self.games.on_key(key);
                }
            }
            AppId::Composer => match key {
                Key::Navi => self.composer.play_preview(&mut self.buzzer),
                Key::Clear => self.active_app = AppId::MainMenu,
                _ => {}
            },
            AppId::Tools => match key {
                Key::Up | Key::Down => self.tools.next_tool(),
                Key::Navi => self.timer.stopwatch.toggle(),
                Key::Clear => self.active_app = AppId::MainMenu,
                _ => {}
            },
            AppId::Settings => match key {
                Key::Navi => {
                    self.torch.toggle();
                }
                Key::Up | Key::Down => {
                    self.settings.font_scale = match self.settings.font_scale {
                        FontScale::Normal => FontScale::Large,
                        FontScale::Large => FontScale::Normal,
                    };
                }
                Key::Clear => self.active_app = AppId::MainMenu,
                _ => {}
            },
        }
    }

    pub fn render(&mut self) {
        let navi = match self.active_app {
            AppId::Idle => "Menu",
            AppId::MainMenu => "Select",
            AppId::Settings => "Torch",
            _ => "OK",
        };
        draw_chrome(
            &mut self.fb,
            StatusBar {
                signal_bars: self.modem.signal_bars,
                torch_on: self.torch.on,
                unread_sms: self.fs.unread_sms_count() > 0,
                battery_bars: self.battery.bars(),
            },
            navi,
        );

        match self.active_app {
            AppId::Idle => render_idle(
                &mut self.fb,
                self.timer.clock,
                self.modem.band,
                self.settings.font_scale,
                self.timer.screensaver_active,
                self.tick_counter,
            ),
            AppId::MainMenu => {
                self.fb
                    .draw_str(4, CONTENT_Y + 1, "Menu", true, FontScale::Normal);
                for row in 0..3 {
                    let idx = self.menu_scroll + row;
                    if let Some((label, _)) = MENU_ITEMS.get(idx) {
                        let y = CONTENT_Y + 12 + (row as i32) * LINE_H;
                        if idx == self.menu_cursor {
                            self.fb.fill_rect(2, y - 1, 92, LINE_H, true);
                            self.fb.draw_str(4, y, label, false, FontScale::Normal);
                        } else {
                            self.fb.draw_str(4, y, label, true, FontScale::Normal);
                        }
                    }
                }
            }
            AppId::Messages => self.messaging.render(&mut self.fb, &self.fs, &self.t9),
            AppId::Phone => self.phone.render(&mut self.fb, self.modem.call_state, &self.fs),
            AppId::Phonebook => self.phonebook.render(&mut self.fb, &self.fs),
            AppId::Games => self.games.render(&mut self.fb),
            AppId::Composer => self.composer.render(&mut self.fb),
            AppId::Tools => self
                .tools
                .render(&mut self.fb, &self.timer.stopwatch, self.timer.alarm_enabled),
            AppId::Settings => self.settings.render(&mut self.fb, &self.torch),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use n1100_drivers::keypad::KeyEvent;

    #[test]
    fn nokia_1100_boot_and_hold_clear_flashlight_shortcut() {
        let mut os = N1100Os::new();
        os.boot();
        assert_eq!(os.active_app, AppId::Idle);
        assert!(!os.torch.on);

        os.dispatch_event(KernelEvent::Key(KeyEvent {
            key: Key::Clear,
            action: KeyAction::LongPress,
        }));
        assert!(os.torch.on);

        os.dispatch_event(KernelEvent::Key(KeyEvent {
            key: Key::Navi,
            action: KeyAction::Press,
        }));
        assert_eq!(os.active_app, AppId::MainMenu);
    }
}
