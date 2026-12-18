#![cfg_attr(not(test), no_std)]

pub mod buzzer;
pub mod flash;
pub mod gsm;
pub mod keypad;
pub mod mono_lcd;
pub mod pmu;
pub mod torch;

/// Nokia 1100 Hardware & Feature Specifications (DCT-4 Series 30).
pub mod specs {
    pub const DEVICE_NAME: &str = "Nokia 1100";
    pub const MANUFACTURER: &str = "Nokia";
    pub const PLATFORM: &str = "DCT-4 Series 30 (UPP2M)";
    pub const ANNOUNCED_YEAR: u16 = 2003;

    // Display: Monochrome 1-bit graphic LCD, 96 x 65 px (4 text lines)
    pub const DISPLAY_WIDTH: usize = 96;
    pub const DISPLAY_HEIGHT: usize = 65;
    pub const TEXT_LINES: usize = 4;

    // Memory & Storage: 2 MB internal flash, 256 KB SRAM, NO card slot
    pub const INTERNAL_FLASH_BYTES: usize = 2 * 1024 * 1024;
    pub const FLASH_SECTOR_BYTES: usize = 4096;
    pub const FLASH_SECTOR_COUNT: usize = INTERNAL_FLASH_BYTES / FLASH_SECTOR_BYTES;
    pub const HAS_CARD_SLOT: bool = false;

    // Quotas
    pub const PHONEBOOK_CAPACITY: usize = 50;
    pub const CALL_LOG_DIALED: usize = 10;
    pub const CALL_LOG_RECEIVED: usize = 10;
    pub const CALL_LOG_MISSED: usize = 10;
    pub const SMS_CAPACITY: usize = 50;

    // Sound: Monophonic buzzer + composer + vibration
    pub const IS_MONOPHONIC: bool = true;

    // Connectivity: GSM 900/1800 (850/1900 for 1100b), Mini-SIM; NO GPRS, USB, IR, BT, FM, Java
    pub const HAS_GPRS: bool = false;
    pub const HAS_BLUETOOTH: bool = false;
    pub const HAS_IRDA: bool = false;
    pub const HAS_FM_RADIO: bool = false;
    pub const HAS_USB: bool = false;
    pub const HAS_CAMERA: bool = false;
    pub const HAS_JAVA: bool = false;
    pub const HAS_FLASHLIGHT: bool = true;

    // Battery: Removable BL-5C Li-Ion 850 mAh (3.7V), up to 400 h standby, 270 min (4h30m) talk
    pub const BATTERY_CAPACITY_MAH: u32 = 850;
    pub const STANDBY_HOURS_MAX: u32 = 400;
    pub const TALK_MINUTES_MAX: u32 = 270;
}

/// Memory-mapped I/O peripheral base addresses for the Nokia 1100 target.
pub mod mmio_map {
    pub const LCD_BASE: usize = 0x4800_0000;
    pub const KEYPAD_BASE: usize = 0x4800_1000;
    pub const TORCH_BASE: usize = 0x4800_1400;
    pub const FLASH_BASE: usize = 0x4800_2000;
    pub const GSM_UART_BASE: usize = 0x4800_3000;
    pub const SIM_BASE: usize = 0x4800_4000;
    pub const BUZZER_BASE: usize = 0x4800_5000;
    pub const PMU_BASE: usize = 0x4800_7000;
}
