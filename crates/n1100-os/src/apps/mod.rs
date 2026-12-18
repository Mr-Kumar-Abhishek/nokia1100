pub mod composer;
pub mod games;
pub mod idle;
pub mod messaging;
pub mod phone;
pub mod phonebook;
pub mod settings;
pub mod tools;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppId {
    Idle,
    MainMenu,
    Messages,
    Phone,
    Phonebook,
    Games,
    Composer,
    Tools,
    Settings,
}

pub const MENU_ITEMS: &[(&str, AppId)] = &[
    ("Messages (50)", AppId::Messages),
    ("Phonebook (50)", AppId::Phonebook),
    ("Call Register", AppId::Phone),
    ("Games (2)", AppId::Games),
    ("Composer (Mono)", AppId::Composer),
    ("Extras & Tools", AppId::Tools),
    ("Settings/Torch", AppId::Settings),
];
